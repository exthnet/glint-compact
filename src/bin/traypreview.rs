use glint::{render::Shown, sampler::Metrics, trayicon::metric_pixels};
fn main() {
    let dir = std::env::args().nth(1).expect("output directory");
    let shown = Shown {
        cpu: true,
        memory: true,
        gpu: true,
        npu: true,
        disk_activity: false,
        network: false,
        temp: false,
        disk_space: false,
    };
    for (name, values) in [
        ("idle", [0.0, 0.0, 0.0, 0.0]),
        ("typical", [12.0, 68.0, 3.0, 0.0]),
        ("busy", [85.0, 90.0, 70.0, 100.0]),
    ] {
        for size in [16, 24, 32] {
            let m = Metrics {
                cpu: values[0],
                memory: values[1],
                gpu: Some(values[2]),
                npu: Some(values[3]),
                ..Default::default()
            };
            let mut data = format!("P6\n{size} {size}\n255\n").into_bytes();
            for p in metric_pixels(size, &m, shown) {
                data.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8]);
            }
            std::fs::write(format!("{dir}/{name}-{size}.ppm"), data).unwrap();
        }
    }
}
