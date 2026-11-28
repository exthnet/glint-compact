//! The tray icon, drawn from live metrics.
//!
//! The icon is the only glint surface that is always on screen, so it carries
//! one micro-bar per measurement. Pixels go straight into a 32-bit DIB, which
//! keeps the alpha channel exact and involves no font or shape call: at the
//! 16 to 24 pixels Windows gives a tray icon, GDI's own rounding is coarser
//! than writing the bytes.

use windows::Win32::Foundation::COLORREF;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS,
    DeleteObject, GetDC, HBITMAP, ReleaseDC,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, GetSystemMetrics, HICON, ICONINFO, SM_CXSMICON,
};

use crate::readout::{self, Metric, Order};
use crate::render::{Shown, metric_hue, rgb_parts};
use crate::sampler::Metrics;

/// The accent blue of the fallback logo. It reads on a light taskbar and on a
/// dark one.
const LOGO: (u8, u8, u8) = (0x4C, 0x9A, 0xFF);

// Opaque, high-contrast tray-only palette. Window colours stay independent.
const BACKDROP: (u8, u8, u8) = (8, 10, 14);
const TRACK: (u8, u8, u8) = (42, 46, 54);
const CPU_TRAY: (u8, u8, u8) = (80, 230, 255);
const MEMORY_TRAY: (u8, u8, u8) = (255, 230, 100);
const GPU_TRAY: (u8, u8, u8) = (145, 255, 120);
const NPU_TRAY: (u8, u8, u8) = (255, 255, 255);

/// A 32-bit top-down DIB that pixels can be written into directly.
struct Canvas {
    size: i32,
    bitmap: HBITMAP,
    pixels: *mut u32,
}

impl Canvas {
    fn new(size: i32) -> Option<Self> {
        let header = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size,
                // Negative height makes the rows top down, which is easier to
                // reason about than the default bottom-up order.
                biHeight: -size,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels: *mut core::ffi::c_void = std::ptr::null_mut();
        let screen = unsafe { GetDC(None) };
        let bitmap = unsafe {
            CreateDIBSection(
                Some(screen),
                &raw const header,
                DIB_RGB_COLORS,
                &raw mut pixels,
                None,
                0,
            )
        };
        unsafe { ReleaseDC(None, screen) };
        let bitmap = bitmap.ok()?;
        if pixels.is_null() {
            unsafe {
                let _ = DeleteObject(bitmap.into());
            }
            return None;
        }
        let mut canvas = Self {
            size,
            bitmap,
            pixels: pixels.cast::<u32>(),
        };
        canvas.buffer().fill(0);
        Some(canvas)
    }

    fn buffer(&mut self) -> &mut [u32] {
        let count = (self.size * self.size) as usize;
        unsafe { std::slice::from_raw_parts_mut(self.pixels, count) }
    }

    /// Write one premultiplied BGRA pixel.
    fn put(&mut self, x: i32, y: i32, (r, g, b): (u8, u8, u8), alpha: u8) {
        if x < 0 || y < 0 || x >= self.size || y >= self.size {
            return;
        }
        let a = u32::from(alpha);
        let pre = |c: u8| (u32::from(c) * a) / 255;
        let value = (a << 24) | (pre(r) << 16) | (pre(g) << 8) | pre(b);
        let offset = (y * self.size + x) as usize;
        self.buffer()[offset] = value;
    }

    fn rect(&mut self, x0: i32, y0: i32, width: i32, height: i32, color: (u8, u8, u8), alpha: u8) {
        for y in y0..(y0 + height) {
            for x in x0..(x0 + width) {
                self.put(x, y, color, alpha);
            }
        }
    }

    /// Turn the pixels into an icon. A 1-bit mask of zeros means "use the
    /// alpha channel".
    fn into_icon(self) -> HICON {
        let mask: HBITMAP = unsafe { CreateBitmap(self.size, self.size, 1, 1, None) };
        let info = ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask,
            hbmColor: self.bitmap,
        };
        let icon = unsafe { CreateIconIndirect(&info) };
        unsafe {
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteObject(mask.into());
        }
        std::mem::forget(self);
        icon.unwrap_or_default()
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteObject(self.bitmap.into());
        }
    }
}

/// The pixel grid the icon is drawn on.
///
/// This is the size the shell actually displays, measured rather than
/// assumed: a full-bleed probe icon rendered exactly 16 x 16 on this machine
/// at 100% scaling. Supplying larger art does not buy resolution — the shell
/// downscales it and the bars come back blurred — so the icon is drawn
/// native and crisp, and the bar tips are antialiased by hand instead.
fn icon_size() -> i32 {
    unsafe { GetSystemMetrics(SM_CXSMICON) }.clamp(16, 64)
}

/// The bars the icon carries, top to bottom, in the order the window draws
/// its rows.
///
/// Disk space is left out on purpose: it is per drive, so it has no single
/// value a bar could show.
fn bars(metrics: &Metrics, shown: Shown) -> Vec<(&'static str, f32, &'static str, COLORREF)> {
    bars_ordered(metrics, shown, Order::default())
}

fn bars_ordered(
    metrics: &Metrics,
    shown: Shown,
    order: Order,
) -> Vec<(&'static str, f32, &'static str, COLORREF)> {
    readout::selected_ordered(metrics, &shown, order)
        .into_iter()
        .filter(|r| r.metric != Metric::DiskSpace)
        .map(|reading| {
            let label = match reading.metric {
                Metric::Cpu => "CPU",
                Metric::Memory => "MEM",
                Metric::Gpu => "GPU",
                Metric::Network => "NET",
                Metric::Npu => "NPU",
                Metric::Disk => "DISK",
                Metric::Temperature => "TEMP",
                Metric::DiskSpace => unreachable!(),
            };
            (
                label,
                reading.value.unwrap_or(0.0),
                reading.metric.unit(),
                metric_hue(reading.metric),
            )
        })
        .collect()
}

/// The same list the icon draws, for the hover text.
///
/// The tooltip reads top to bottom in the order the strips are stacked, which
/// is the only thing naming them: the icon has no room for letters. Both come
/// from this one list so they cannot drift apart.
pub fn readings(metrics: &Metrics, shown: Shown) -> Vec<(&'static str, f32, &'static str)> {
    bars(metrics, shown)
        .into_iter()
        .map(|(label, value, unit, _)| (label, value, unit))
        .collect()
}

/// The pixel height of each bar: what the icon would actually look like.
///
/// The caller compares this with the last one drawn and skips the rebuild
/// when it has not moved. Quantising at the pixel rather than the percent is
/// what makes an idle machine free: a CPU jittering between 0% and 2% maps to
/// the same zero-height bar, so nothing is redrawn.
pub fn signature(metrics: &Metrics, shown: Shown) -> Vec<i32> {
    signature_ordered(metrics, shown, Order::default())
}

pub fn signature_ordered(metrics: &Metrics, shown: Shown, order: Order) -> Vec<i32> {
    let size = icon_size();
    bars_ordered(metrics, shown, order)
        .iter()
        .flat_map(|(_, value, _, hue)| {
            let fraction = ((value.clamp(0.0, 100.0) / 100.0)
                * (size - 2 * (size / 16).max(1)) as f32
                * 255.0)
                .round() as i32;
            // Include identity: equal readings in a different order still redraw.
            [hue.0 as i32, fraction]
        })
        .collect()
}

/// Draw the tray icon for the current reading.
///
/// One horizontal strip per measurement, filling left to right. A length
/// along the full width reads far better at 16 px than the height of a
/// 2-pixel-wide column, which is what this replaced.
///
/// Falls back to the static logo when no measurement is selected, so the icon
/// never becomes an empty square the user cannot find.
/// Pure raster shared by the live icon, pixel tests and preview generator.
/// The narrow colour key on the left identifies even a resource at 0%.
/// Only the separate bar to its right represents utilisation.
pub fn metric_pixels(size: i32, metrics: &Metrics, shown: Shown) -> Vec<u32> {
    metric_pixels_ordered(size, metrics, shown, Order::default())
}

pub fn metric_pixels_ordered(size: i32, metrics: &Metrics, shown: Shown, order: Order) -> Vec<u32> {
    assert!((16..=64).contains(&size));
    let readings = bars_ordered(metrics, shown, order);
    let mut pixels = vec![opaque(BACKDROP); (size * size) as usize];
    let count = readings.len() as i32;
    if count == 0 {
        return pixels;
    }
    let marker = (size / 16).max(1);
    let gutter = (size / 16).max(1);
    let start = marker + gutter;
    let width = size - start;
    let edge = |index: i32| (index * size + count / 2) / count;
    for (index, (label, percent, _, hue)) in readings.iter().enumerate() {
        let top = edge(index as i32);
        let bottom = edge(index as i32 + 1);
        let separator = if index + 1 < readings.len() { 1 } else { 0 };
        let height = (bottom - top - separator).max(1);
        let colour = match *label {
            "CPU" => CPU_TRAY,
            "MEM" => MEMORY_TRAY,
            "GPU" => GPU_TRAY,
            "NPU" => NPU_TRAY,
            "DISK" => (255, 180, 120),
            "NET" => (255, 160, 235),
            "TEMP" => (215, 255, 100),
            _ => rgb_parts(*hue),
        };
        let exact = (percent.clamp(0.0, 100.0) / 100.0) * width as f32;
        let whole = exact.floor() as i32;
        let fraction = exact - whole as f32;
        for y in top..(top + height).min(size) {
            for x in 0..marker {
                pixels[(y * size + x) as usize] = opaque(colour);
            }
            for x in 0..width {
                let c = if x < whole {
                    colour
                } else if x == whole && fraction > 0.0 {
                    blend(TRACK, colour, fraction)
                } else {
                    TRACK
                };
                pixels[(y * size + start + x) as usize] = opaque(c);
            }
        }
    }
    pixels
}

fn opaque((r, g, b): (u8, u8, u8)) -> u32 {
    0xff00_0000 | (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)
}

fn blend(a: (u8, u8, u8), b: (u8, u8, u8), fraction: f32) -> (u8, u8, u8) {
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * fraction).round() as u8;
    (mix(a.0, b.0), mix(a.1, b.1), mix(a.2, b.2))
}

pub fn metric_icon(metrics: &Metrics, shown: Shown) -> HICON {
    metric_icon_ordered(metrics, shown, Order::default())
}

pub fn metric_icon_ordered(metrics: &Metrics, shown: Shown, order: Order) -> HICON {
    if bars_ordered(metrics, shown, order).is_empty() {
        return logo_icon();
    }
    let size = icon_size();
    let Some(mut canvas) = Canvas::new(size) else {
        return HICON::default();
    };
    canvas
        .buffer()
        .copy_from_slice(&metric_pixels_ordered(size, metrics, shown, order));
    canvas.into_icon()
}

/// Four bars of rising height: the mark, for when there is nothing to show.
pub fn logo_icon() -> HICON {
    let size = icon_size();
    let Some(mut canvas) = Canvas::new(size) else {
        return HICON::default();
    };
    let count = 4;
    let gap = (size / 12).max(1);
    let width = ((size - gap * (count - 1)) / count).max(1);
    let start = (size - (width * count + gap * (count - 1))) / 2;
    for index in 0..count {
        let height = (size * (index + 2)) / (count + 1);
        canvas.rect(
            start + index * (width + gap),
            size - height,
            width,
            height,
            LOGO,
            0xFF,
        );
    }
    canvas.into_icon()
}

#[cfg(test)]
mod contrast_tests {
    use super::*;
    #[test]
    fn equal_readings_still_change_pixels_signature_and_tooltip_order_after_reordering() {
        let show = Shown {
            npu: true,
            network: false,
            ..Shown::default()
        };
        let metrics = Metrics {
            cpu: 0.0,
            memory: 0.0,
            gpu: Some(0.0),
            npu: Some(0.0),
            ..Default::default()
        };
        let order = Order::from_keys(["npu", "gpu", "cpu", "memory"]);
        assert_ne!(
            signature_ordered(&metrics, show, order),
            signature_ordered(&metrics, show, Order::default())
        );
        let pixels = metric_pixels_ordered(16, &metrics, show, order);
        assert_eq!(pixels[0], opaque(NPU_TRAY));
        assert_eq!(pixels[4 * 16], opaque(GPU_TRAY));
        assert_eq!(pixels[8 * 16], opaque(CPU_TRAY));
        assert_eq!(pixels[12 * 16], opaque(MEMORY_TRAY));
        assert_eq!(
            readout::selected_ordered(&metrics, &show, order)[0].tooltip(),
            "NPU: 0%"
        );
        let labels: Vec<_> = bars_ordered(&metrics, show, order)
            .into_iter()
            .map(|b| b.0)
            .collect();
        assert_eq!(labels, vec!["NPU", "GPU", "CPU", "MEM"]);
    }
    #[test]
    fn every_selection_changes_tray_count_and_order_with_the_window() {
        for mask in 0u16..256 {
            let mut selection = Shown {
                cpu: false,
                memory: false,
                gpu: false,
                npu: false,
                disk_activity: false,
                network: false,
                temp: false,
                disk_space: false,
            };
            for (index, metric) in Metric::ALL.into_iter().enumerate() {
                if mask & (1 << index) != 0 {
                    metric.toggle(&mut selection);
                }
            }
            let metrics = Metrics::default();
            let expected = readout::selected(&metrics, &selection)
                .into_iter()
                .filter(|r| r.metric != Metric::DiskSpace)
                .count();
            assert_eq!(bars(&metrics, selection).len(), expected);
        }
        let defaults = bars(&Metrics::default(), Shown::default());
        assert_eq!(
            defaults.iter().map(|bar| bar.0).collect::<Vec<_>>(),
            vec!["CPU", "MEM", "GPU", "NET"]
        );
    }
    fn shown() -> Shown {
        Shown {
            cpu: true,
            memory: true,
            gpu: true,
            npu: true,
            disk_activity: false,
            network: false,
            temp: false,
            disk_space: false,
        }
    }
    fn luminance((r, g, b): (u8, u8, u8)) -> f64 {
        let linear = |c: u8| {
            let v = c as f64 / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
    }
    #[test]
    fn all_four_colours_have_strong_contrast_against_track() {
        for colour in [CPU_TRAY, MEMORY_TRAY, GPU_TRAY, NPU_TRAY] {
            assert!((luminance(colour) + 0.05) / (luminance(TRACK) + 0.05) >= 7.0);
        }
    }
    #[test]
    fn zero_usage_has_visible_keys_separators_and_no_filled_bar() {
        let pixels = metric_pixels(16, &Metrics::default(), shown());
        for (row, colour) in [CPU_TRAY, MEMORY_TRAY, GPU_TRAY, NPU_TRAY]
            .into_iter()
            .enumerate()
        {
            assert_eq!(pixels[row * 4 * 16], opaque(colour));
            assert_eq!(pixels[row * 4 * 16 + 1], opaque(BACKDROP));
            assert_eq!(pixels[row * 4 * 16 + 2], opaque(TRACK));
        }
        for x in 0..16 {
            assert_eq!(pixels[3 * 16 + x], opaque(BACKDROP));
        }
    }
    #[test]
    fn full_usage_and_fractional_tips_stay_opaque_at_all_icon_sizes() {
        for size in [16, 20, 24, 32, 48, 64] {
            for value in [0.0, 1.0, 7.3, 50.0, 99.9, 100.0] {
                let m = Metrics {
                    cpu: value,
                    memory: value,
                    gpu: Some(value),
                    npu: Some(value),
                    ..Default::default()
                };
                let pixels = metric_pixels(size, &m, shown());
                assert!(pixels.iter().all(|p| p >> 24 == 255));
                if value == 100.0 {
                    assert_eq!(pixels[(size - 1) as usize], opaque(CPU_TRAY));
                }
            }
        }
    }
}
