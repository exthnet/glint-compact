//! Render synthetic examples through the real renderer; never capture the desktop.
use glint::config::Show;
use glint::render::{Layout, Renderer};
use glint::sampler::{Histories, Metrics, Volume};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS,
    DeleteDC, DeleteObject, GetDC, ReleaseDC, SelectObject,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::args().nth(1).ok_or("output directory required")?;
    let metrics = Metrics {
        cpu: 12.0,
        memory: 68.0,
        gpu: Some(3.0),
        npu: Some(0.0),
        disk: 8.0,
        network: Some(2.0),
        temp: Some(43.0),
        volumes: vec![
            Volume {
                label: "C:".into(),
                used_bytes: 76,
                total_bytes: 100,
            },
            Volume {
                label: "D:".into(),
                used_bytes: 24,
                total_bytes: 100,
            },
        ],
        ..Default::default()
    };
    for (name, shown) in [
        ("default", Show::default()),
        (
            "all",
            Show {
                cpu: true,
                memory: true,
                gpu: true,
                npu: true,
                disk_activity: true,
                network: true,
                temp: true,
                disk_space: true,
            },
        ),
    ] {
        let mut renderer = Renderer::new();
        let disk_width = renderer.disk_line_width(96, &metrics.volumes);
        let layout = Layout::new(96, shown, disk_width);
        unsafe {
            let screen = GetDC(None);
            let dc = CreateCompatibleDC(Some(screen));
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: layout.width,
                    biHeight: -layout.height,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut pixels: *mut core::ffi::c_void = std::ptr::null_mut();
            let bitmap = CreateDIBSection(
                Some(screen),
                &raw const info,
                DIB_RGB_COLORS,
                &raw mut pixels,
                None,
                0,
            )?;
            ReleaseDC(None, screen);
            let previous = SelectObject(dc, bitmap.into());
            renderer.paint(dc, &layout, &metrics, &Histories::default());
            let pixels = std::slice::from_raw_parts(
                pixels.cast::<u32>(),
                (layout.width * layout.height) as usize,
            );
            let mut ppm = format!("P6\n{} {}\n255\n", layout.width, layout.height).into_bytes();
            for pixel in pixels {
                ppm.extend_from_slice(&[(pixel >> 16) as u8, (pixel >> 8) as u8, *pixel as u8]);
            }
            std::fs::write(format!("{dir}/{name}.ppm"), ppm)?;
            SelectObject(dc, previous);
            let _ = DeleteObject(bitmap.into());
            let _ = DeleteDC(dc);
        }
    }
    Ok(())
}
