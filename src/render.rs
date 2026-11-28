//! Compact, single-line GDI renderer. Derived from Glint 0.4.1 (MIT).
use crate::readout::{self, Metric, Order};
use crate::sampler::{Histories, Metrics, Volume};
use windows::Win32::Foundation::{COLORREF, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CLEARTYPE_QUALITY, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW,
    CreateSolidBrush, DEFAULT_CHARSET, DT_CENTER, DT_SINGLELINE, DT_VCENTER, DeleteDC,
    DeleteObject, DrawTextW, FF_DONTCARE, FW_SEMIBOLD, FillRect, GetDC, HBITMAP, HDC, HFONT,
    HGDIOBJ, OUT_DEFAULT_PRECIS, ReleaseDC, SRCCOPY, SelectObject, SetBkMode, SetTextColor,
    TRANSPARENT, VARIABLE_PITCH,
};
use windows::core::PCWSTR;
pub(crate) const fn rgb(red: u8, green: u8, blue: u8) -> COLORREF {
    COLORREF((red as u32) | ((green as u32) << 8) | ((blue as u32) << 16))
}

pub(crate) const BACKGROUND: COLORREF = rgb(0x1C, 0x1C, 0x1E);
pub(crate) const TEXT_DIM: COLORREF = rgb(0x8E, 0x8E, 0x93);

pub const CPU_HUE: COLORREF = rgb(0x4C, 0x9A, 0xFF);
pub const MEMORY_HUE: COLORREF = rgb(0xA7, 0x8B, 0xFA);
pub const GPU_HUE: COLORREF = rgb(0x34, 0xD3, 0x99);
pub const NPU_HUE: COLORREF = rgb(0x22, 0xD3, 0xEE);
pub const DISK_HUE: COLORREF = rgb(0x94, 0xA3, 0xB8);
pub const NETWORK_HUE: COLORREF = rgb(0xF4, 0x72, 0xB6);
pub const TEMP_HUE: COLORREF = rgb(0xA3, 0xE6, 0x35);

/// GLINT-ALERT-COLOR thresholds.
const AMBER: COLORREF = rgb(0xF5, 0x9E, 0x0B);
const RED: COLORREF = rgb(0xEF, 0x44, 0x44);
pub const AMBER_AT: f32 = 80.0;
pub const RED_AT: f32 = 95.0;

/// The colour a row takes at `percent` (GLINT-ALERT-COLOR).
pub fn alert_color(percent: f32, hue: COLORREF) -> COLORREF {
    if percent >= RED_AT {
        RED
    } else if percent >= AMBER_AT {
        AMBER
    } else {
        hue
    }
}

/// The red, green and blue of a `COLORREF`, for code that builds pixels by
/// hand rather than asking GDI to draw.
pub fn rgb_parts(color: COLORREF) -> (u8, u8, u8) {
    (
        (color.0 & 0xff) as u8,
        ((color.0 >> 8) & 0xff) as u8,
        ((color.0 >> 16) & 0xff) as u8,
    )
}

pub type Shown = crate::config::Show;

#[derive(Clone, Copy, Debug)]
pub struct Hardware {
    pub gpu: bool,
    pub npu: bool,
    pub network: bool,
    pub temp: bool,
    pub volumes: bool,
}

impl Shown {
    pub fn resolve(show: &crate::config::Show, _has: Hardware) -> Self {
        // Preserve an explicitly selected unavailable item as --.
        *show
    }

    pub fn any(&self) -> bool {
        self.cpu
            || self.memory
            || self.gpu
            || self.npu
            || self.disk_activity
            || self.network
            || self.temp
            || self.disk_space
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub dpi: u32,
    pub width: i32,
    pub height: i32,
    pub minimize_rect: RECT,
    pub taskmgr_rect: RECT,
    pub header_bottom: i32,
    pub shown: Shown,
    pub disk_width: i32,
    pub order: Order,
}

fn scale(value: i32, dpi: u32) -> i32 {
    (value * dpi as i32 / 96).max(1)
}

impl Layout {
    pub fn new(dpi: u32, shown: Shown, disk_width: i32) -> Self {
        let disk_width = disk_width.max(scale(56, dpi));
        let content: i32 = Metric::ALL
            .into_iter()
            .filter(|m| m.enabled(&shown))
            .map(|metric| {
                if metric == Metric::DiskSpace {
                    disk_width
                } else {
                    scale(metric.logical_width(), dpi)
                }
            })
            .sum();
        let height = scale(26, dpi);
        Self {
            dpi,
            width: scale(4, dpi) * 2 + content.max(scale(56, dpi)),
            height,
            minimize_rect: RECT::default(),
            taskmgr_rect: RECT::default(),
            header_bottom: height,
            shown,
            disk_width,
            order: Order::default(),
        }
    }
    pub fn cell_width(&self, metric: Metric) -> i32 {
        if metric == Metric::DiskSpace {
            self.disk_width
        } else {
            scale(metric.logical_width(), self.dpi)
        }
    }
    pub fn with_order(mut self, order: Order) -> Self {
        self.order = order;
        self
    }
}

pub fn metric_hue(metric: Metric) -> COLORREF {
    match metric {
        Metric::Cpu => CPU_HUE,
        Metric::Memory => MEMORY_HUE,
        Metric::Gpu => GPU_HUE,
        Metric::Npu => NPU_HUE,
        Metric::Disk | Metric::DiskSpace => DISK_HUE,
        Metric::Network => NETWORK_HUE,
        Metric::Temperature => TEMP_HUE,
    }
}

pub fn contains(rect: &RECT, p: POINT) -> bool {
    p.x >= rect.left && p.x < rect.right && p.y >= rect.top && p.y < rect.bottom
}

pub struct Renderer {
    dc: HDC,
    bitmap: HBITMAP,
    old_bitmap: HGDIOBJ,
    font: HFONT,
    size: (i32, i32),
    dpi: u32,
}

impl Renderer {
    pub fn new() -> Self {
        Self {
            dc: HDC::default(),
            bitmap: HBITMAP::default(),
            old_bitmap: HGDIOBJ::default(),
            font: HFONT::default(),
            size: (0, 0),
            dpi: 0,
        }
    }
    pub fn disk_line_width(&mut self, dpi: u32, volumes: &[Volume]) -> i32 {
        use windows::Win32::Foundation::SIZE;
        use windows::Win32::Graphics::Gdi::GetTextExtentPoint32W;
        let worst = if volumes.is_empty() {
            "S --".to_owned()
        } else {
            format!(
                "S {}",
                volumes
                    .iter()
                    .map(|v| format!("{}100%", v.label))
                    .collect::<Vec<_>>()
                    .join(" ")
            )
        };
        let text: Vec<u16> = worst.encode_utf16().collect();
        let mut extent = SIZE::default();
        unsafe {
            let dc = GetDC(None);
            let f = font(scale(13, dpi), FW_SEMIBOLD.0 as i32);
            let old = SelectObject(dc, f.into());
            let _ = GetTextExtentPoint32W(dc, &text, &mut extent);
            SelectObject(dc, old);
            let _ = DeleteObject(f.into());
            ReleaseDC(None, dc);
        }
        extent.cx + scale(12, dpi)
    }
    fn release(&mut self) {
        unsafe {
            if !self.dc.is_invalid() {
                if !self.old_bitmap.is_invalid() {
                    SelectObject(self.dc, self.old_bitmap);
                }
                let _ = DeleteDC(self.dc);
            }
            if !self.bitmap.is_invalid() {
                let _ = DeleteObject(self.bitmap.into());
            }
            if !self.font.is_invalid() {
                let _ = DeleteObject(self.font.into());
            }
        }
        self.dc = HDC::default();
        self.bitmap = HBITMAP::default();
        self.font = HFONT::default();
        self.old_bitmap = HGDIOBJ::default();
        self.size = (0, 0);
        self.dpi = 0;
    }
    fn prepare(&mut self, l: &Layout) {
        if self.size == (l.width, l.height) && self.dpi == l.dpi {
            return;
        }
        self.release();
        unsafe {
            let screen = GetDC(None);
            self.dc = CreateCompatibleDC(Some(screen));
            self.bitmap = CreateCompatibleBitmap(screen, l.width, l.height);
            ReleaseDC(None, screen);
            if !self.dc.is_invalid() && !self.bitmap.is_invalid() {
                self.old_bitmap = SelectObject(self.dc, self.bitmap.into());
            }
        }
        self.font = font(scale(13, l.dpi), FW_SEMIBOLD.0 as i32);
        self.size = (l.width, l.height);
        self.dpi = l.dpi;
    }
    pub fn paint(&mut self, target: HDC, l: &Layout, m: &Metrics, _history: &Histories) {
        self.prepare(l);
        if self.dc.is_invalid() || self.bitmap.is_invalid() {
            return;
        }
        let readings = readout::selected_ordered(m, &l.shown, l.order);
        unsafe {
            let brush = CreateSolidBrush(BACKGROUND);
            FillRect(
                self.dc,
                &RECT {
                    left: 0,
                    top: 0,
                    right: l.width,
                    bottom: l.height,
                },
                brush,
            );
            let _ = DeleteObject(brush.into());
            SetBkMode(self.dc, TRANSPARENT);
            let old = SelectObject(self.dc, self.font.into());
            let mut x = scale(4, l.dpi);
            for reading in &readings {
                let width = l.cell_width(reading.metric);
                let mut rect = RECT {
                    left: x,
                    top: 0,
                    right: x + width,
                    bottom: l.height,
                };
                let hue = metric_hue(reading.metric);
                let color = reading.value.map(|v| alert_color(v, hue)).unwrap_or(
                    if reading.metric == Metric::DiskSpace {
                        hue
                    } else {
                        TEXT_DIM
                    },
                );
                SetTextColor(self.dc, color);
                let mut utf: Vec<u16> = reading.text.encode_utf16().collect();
                DrawTextW(
                    self.dc,
                    &mut utf,
                    &mut rect,
                    DT_CENTER | DT_SINGLELINE | DT_VCENTER,
                );
                x += width;
            }
            if readings.is_empty() {
                SetTextColor(self.dc, TEXT_DIM);
                let mut text: Vec<u16> = "Right click".encode_utf16().collect();
                let mut rect = RECT {
                    left: 0,
                    top: 0,
                    right: l.width,
                    bottom: l.height,
                };
                DrawTextW(
                    self.dc,
                    &mut text,
                    &mut rect,
                    DT_CENTER | DT_SINGLELINE | DT_VCENTER,
                );
            }
            SelectObject(self.dc, old);
            let _ = BitBlt(
                target,
                0,
                0,
                l.width,
                l.height,
                Some(self.dc),
                0,
                0,
                SRCCOPY,
            );
        }
    }
}
impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}
impl Drop for Renderer {
    fn drop(&mut self) {
        self.release();
    }
}
pub(crate) fn font(height: i32, weight: i32) -> HFONT {
    let face: Vec<u16> = "Segoe UI"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        CreateFontW(
            -height,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            windows::Win32::Graphics::Gdi::CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            (VARIABLE_PITCH.0 | FF_DONTCARE.0) as u32,
            PCWSTR(face.as_ptr()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_selection_has_enough_width_for_its_formatted_values() {
        use windows::Win32::Foundation::SIZE;
        use windows::Win32::Graphics::Gdi::GetTextExtentPoint32W;
        let metrics = Metrics {
            cpu: 100.0,
            memory: 100.0,
            gpu: Some(100.0),
            npu: Some(100.0),
            disk: 100.0,
            network: Some(100.0),
            temp: Some(100.0),
            volumes: vec![
                Volume {
                    label: "C:".into(),
                    used_bytes: 100,
                    total_bytes: 100,
                },
                Volume {
                    label: "D:".into(),
                    used_bytes: 100,
                    total_bytes: 100,
                },
            ],
            ..Default::default()
        };
        let mut renderer = Renderer::new();
        for dpi in [96, 144, 192]
            .into_iter()
            .flat_map(|dpi| [70, 85, 100, 125, 160].map(move |percent| dpi * percent / 100))
        {
            let disk_width = renderer.disk_line_width(dpi, &metrics.volumes);
            unsafe {
                let dc = GetDC(None);
                let f = font(scale(13, dpi), FW_SEMIBOLD.0 as i32);
                let old = SelectObject(dc, f.into());
                for mask in 0u16..256 {
                    let mut show = Shown {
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
                            metric.toggle(&mut show);
                        }
                    }
                    let layout = Layout::new(dpi, show, disk_width);
                    let mut total = scale(4, dpi) * 2;
                    for reading in readout::selected(&metrics, &show) {
                        let text: Vec<u16> = reading.text.encode_utf16().collect();
                        let mut size = SIZE::default();
                        assert!(GetTextExtentPoint32W(dc, &text, &mut size).as_bool());
                        let width = layout.cell_width(reading.metric);
                        assert!(
                            size.cx <= width,
                            "{}: {} > {width} at {dpi} dpi",
                            reading.text,
                            size.cx
                        );
                        total += width;
                    }
                    assert!(total <= layout.width);
                }
                SelectObject(dc, old);
                let _ = DeleteObject(f.into());
                ReleaseDC(None, dc);
            }
        }
    }
    #[test]
    fn maximum_percent_text_fits_every_supported_size() {
        use windows::Win32::Foundation::SIZE;
        use windows::Win32::Graphics::Gdi::GetTextExtentPoint32W;
        for screen_dpi in [96, 144, 192] {
            for percent in [70, 85, 100, 125, 160] {
                let dpi = screen_dpi * percent / 100;
                let cell = scale(56, dpi);
                unsafe {
                    let dc = GetDC(None);
                    let f = font(scale(13, dpi), FW_SEMIBOLD.0 as i32);
                    let old = SelectObject(dc, f.into());
                    for label in [
                        "C 100%", "M 100%", "G 100%", "N 100%", "N --", "D 100%", "T 100°C",
                    ] {
                        let text: Vec<u16> = label.encode_utf16().collect();
                        let mut size = SIZE::default();
                        assert!(GetTextExtentPoint32W(dc, &text, &mut size).as_bool());
                        assert!(
                            size.cx <= cell,
                            "{label} at {dpi} DPI: {} > {cell}",
                            size.cx
                        );
                        assert!(size.cy <= scale(26, dpi));
                    }
                    SelectObject(dc, old);
                    let _ = DeleteObject(f.into());
                    ReleaseDC(None, dc);
                }
            }
        }
    }
    #[test]
    fn compact_dimensions_and_dpi() {
        let show = crate::config::Show::default();
        let shown = Shown::resolve(
            &show,
            Hardware {
                gpu: true,
                npu: true,
                network: false,
                temp: false,
                volumes: false,
            },
        );
        let normal = Layout::new(96, shown, 0);
        assert_eq!((normal.width, normal.height), (244, 26));
        let hidpi = Layout::new(192, shown, 0);
        assert_eq!((hidpi.width, hidpi.height), (488, 52));
        assert_eq!(normal.header_bottom, normal.height);
    }
    #[test]
    fn unavailable_npu_keeps_an_explicit_slot() {
        let shown = Shown::resolve(
            &crate::config::Show {
                npu: true,
                ..Default::default()
            },
            Hardware {
                gpu: false,
                npu: false,
                network: false,
                temp: false,
                volumes: false,
            },
        );
        assert!(shown.npu);
        assert_eq!(Layout::new(96, shown, 0).width, 300);
    }
}
