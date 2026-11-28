//! Shared definitions for selectable measurements, menu entries and readouts.
use crate::config::Show;
use crate::sampler::Metrics;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Metric {
    Cpu,
    Memory,
    Gpu,
    Npu,
    Disk,
    Network,
    Temperature,
    DiskSpace,
}

impl Metric {
    pub const ALL: [Self; 8] = [
        Self::Cpu,
        Self::Memory,
        Self::Gpu,
        Self::Network,
        Self::Npu,
        Self::Disk,
        Self::Temperature,
        Self::DiskSpace,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Cpu => "CPU",
            Self::Memory => "Memory",
            Self::Gpu => "GPU",
            Self::Npu => "NPU",
            Self::Disk => "Disk activity",
            Self::Network => "Network",
            Self::Temperature => "Firmware temperature",
            Self::DiskSpace => "Disk space (window)",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::Memory => "memory",
            Self::Gpu => "gpu",
            Self::Npu => "npu",
            Self::Disk => "diskActivity",
            Self::Network => "network",
            Self::Temperature => "temp",
            Self::DiskSpace => "diskSpace",
        }
    }
    pub fn short(self) -> &'static str {
        match self {
            Self::Cpu => "C",
            Self::Memory => "M",
            Self::Gpu => "G",
            Self::Npu => "N",
            Self::Disk => "D",
            Self::Network => "NW",
            Self::Temperature => "T",
            Self::DiskSpace => "S",
        }
    }
    pub fn unit(self) -> &'static str {
        if self == Self::Temperature {
            "\u{00b0}C"
        } else {
            "%"
        }
    }
    pub fn logical_width(self) -> i32 {
        match self {
            Self::Network => 68,
            _ => 56,
        }
    }
    pub fn enabled(self, show: &Show) -> bool {
        match self {
            Self::Cpu => show.cpu,
            Self::Memory => show.memory,
            Self::Gpu => show.gpu,
            Self::Npu => show.npu,
            Self::Disk => show.disk_activity,
            Self::Network => show.network,
            Self::Temperature => show.temp,
            Self::DiskSpace => show.disk_space,
        }
    }
    pub fn toggle(self, show: &mut Show) {
        let flag = match self {
            Self::Cpu => &mut show.cpu,
            Self::Memory => &mut show.memory,
            Self::Gpu => &mut show.gpu,
            Self::Npu => &mut show.npu,
            Self::Disk => &mut show.disk_activity,
            Self::Network => &mut show.network,
            Self::Temperature => &mut show.temp,
            Self::DiskSpace => &mut show.disk_space,
        };
        *flag = !*flag;
    }
    pub fn value(self, metrics: &Metrics) -> Option<f32> {
        match self {
            Self::Cpu => Some(metrics.cpu),
            Self::Memory => Some(metrics.memory),
            Self::Gpu => metrics.gpu,
            Self::Npu => metrics.npu,
            Self::Disk => Some(metrics.disk),
            Self::Network => metrics.network,
            Self::Temperature => metrics.temp,
            Self::DiskSpace => None,
        }
    }
}

/// A complete permutation, including hidden items so re-enabling them is stable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order([Metric; 8]);

impl Default for Order {
    fn default() -> Self {
        Self(Metric::ALL)
    }
}

impl Order {
    pub fn items(&self) -> &[Metric; 8] {
        &self.0
    }
    pub fn from_keys<'a>(keys: impl IntoIterator<Item = &'a str>) -> Self {
        let mut items = Metric::ALL;
        let mut count = 0;
        for key in keys {
            if let Some(metric) = Metric::ALL.into_iter().find(|metric| metric.key() == key)
                && !items[..count].contains(&metric)
            {
                items[count] = metric;
                count += 1;
            }
        }
        for metric in Metric::ALL {
            if !items[..count].contains(&metric) {
                items[count] = metric;
                count += 1;
            }
        }
        Self(items)
    }
    /// Swap with the neighbouring visible item; hidden positions do not block movement.
    pub fn move_visible(&mut self, show: &Show, metric: Metric, earlier: bool) -> bool {
        let visible: Vec<usize> = self
            .0
            .iter()
            .enumerate()
            .filter(|(_, m)| m.enabled(show))
            .map(|(i, _)| i)
            .collect();
        let Some(index) = visible.iter().position(|&i| self.0[i] == metric) else {
            return false;
        };
        let neighbour = if earlier {
            index.checked_sub(1)
        } else {
            index.checked_add(1).filter(|i| *i < visible.len())
        };
        let Some(neighbour) = neighbour else {
            return false;
        };
        self.0.swap(visible[index], visible[neighbour]);
        true
    }
}

#[derive(Debug)]
pub struct Reading {
    pub metric: Metric,
    pub value: Option<f32>,
    pub text: String,
}

impl Reading {
    pub fn tooltip(&self) -> String {
        let value = if self.metric == Metric::DiskSpace {
            self.text
                .strip_prefix("S ")
                .unwrap_or(&self.text)
                .to_owned()
        } else {
            self.value
                .map(|v| format!("{:.0}{}", v.clamp(0.0, 100.0), self.metric.unit()))
                .unwrap_or_else(|| "--".to_owned())
        };
        format!("{}: {value}", self.metric.label())
    }
}

pub fn selected(metrics: &Metrics, show: &Show) -> Vec<Reading> {
    selected_ordered(metrics, show, Order::default())
}

pub fn selected_ordered(metrics: &Metrics, show: &Show, order: Order) -> Vec<Reading> {
    order
        .0
        .into_iter()
        .filter(|metric| metric.enabled(show))
        .map(|metric| {
            let value = metric.value(metrics);
            let text = if metric == Metric::DiskSpace {
                if metrics.volumes.is_empty() {
                    "S --".to_owned()
                } else {
                    let volumes: Vec<_> = metrics
                        .volumes
                        .iter()
                        .map(|volume| format!("{}{:.0}%", volume.label, volume.percent()))
                        .collect();
                    format!("S {}", volumes.join(" "))
                }
            } else {
                value
                    .map(|v| {
                        format!(
                            "{} {:.0}{}",
                            metric.short(),
                            v.clamp(0.0, 100.0),
                            metric.unit()
                        )
                    })
                    .unwrap_or_else(|| format!("{} --", metric.short()))
            };
            Reading {
                metric,
                value,
                text,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn move_visible_uses_visible_neighbours_and_stops_at_the_edges() {
        let show = Show {
            npu: true,
            network: false,
            ..Show::default()
        };
        let mut order = Order::default();
        let initial = order;
        assert!(!order.move_visible(&show, Metric::Cpu, true));
        assert!(!order.move_visible(&show, Metric::Npu, false));
        assert!(!order.move_visible(&show, Metric::Network, true));
        assert_eq!(order, initial);
        assert!(order.move_visible(&show, Metric::Npu, true));
        let metrics = Metrics::default();
        let sequence = selected_ordered(&metrics, &show, order)
            .into_iter()
            .map(|r| r.metric)
            .collect::<Vec<_>>();
        assert_eq!(
            sequence,
            vec![Metric::Cpu, Metric::Memory, Metric::Npu, Metric::Gpu]
        );
        assert!(order.move_visible(&show, Metric::Npu, false));
        assert_eq!(order, initial);
    }
    #[test]
    fn reenabled_items_keep_their_saved_slot_instead_of_appending() {
        let order = Order::from_keys(["npu", "gpu", "cpu", "memory"]);
        let mut show = Show {
            network: false,
            ..Show::default()
        };
        let metrics = Metrics::default();
        assert_eq!(
            selected_ordered(&metrics, &show, order)[0].metric,
            Metric::Gpu
        );
        Metric::Npu.toggle(&mut show);
        let readings = selected_ordered(&metrics, &show, order);
        assert_eq!(
            readings.iter().map(|r| r.metric).collect::<Vec<_>>(),
            vec![Metric::Npu, Metric::Gpu, Metric::Cpu, Metric::Memory]
        );
    }
    #[test]
    fn every_subset_has_exactly_the_selected_items_in_a_stable_order() {
        for mask in 0u16..256 {
            let mut show = Show {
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
            let readings = selected(&Metrics::default(), &show);
            let config = crate::config::Config {
                show,
                ..Default::default()
            };
            assert_eq!(crate::config::Config::parse(&config.serialize()).show, show);
            assert_eq!(readings.len(), mask.count_ones() as usize);
            let expected: Vec<_> = Metric::ALL
                .into_iter()
                .filter(|m| m.enabled(&show))
                .collect();
            assert_eq!(
                readings.iter().map(|r| r.metric).collect::<Vec<_>>(),
                expected
            );
            for metric in Metric::ALL {
                let previous = show;
                metric.toggle(&mut show);
                metric.toggle(&mut show);
                assert_eq!(show, previous);
            }
        }
    }
    #[test]
    fn unavailable_hardware_is_explicit_and_never_claims_zero_percent() {
        let show = Show {
            npu: true,
            ..Show::default()
        };
        let readings = selected(&Metrics::default(), &show);
        let gpu = readings.iter().find(|r| r.metric == Metric::Gpu).unwrap();
        let npu = readings.iter().find(|r| r.metric == Metric::Npu).unwrap();
        assert_eq!(gpu.text, "G --");
        assert_eq!(npu.text, "N --");
        assert_eq!(npu.tooltip(), "NPU: --");
    }
    #[test]
    fn defaults_distinguish_network_from_optional_npu() {
        let show = Show::default();
        let readings = selected(&Metrics::default(), &show);
        assert_eq!(
            readings
                .iter()
                .map(|r| r.metric.short())
                .collect::<Vec<_>>(),
            vec!["C", "M", "G", "NW"]
        );
        assert!(show.network);
        assert!(!show.npu);
        assert_eq!(Metric::Npu.short(), "N");
    }
    #[test]
    fn npu_monitoring_preference_is_distinct_from_the_network_default() {
        let config = crate::config::Config::parse("{\"npu\":true,\"network\":false}");
        let readings = selected(&Metrics::default(), &config.show);
        assert_eq!(
            readings
                .iter()
                .map(|r| r.metric.short())
                .collect::<Vec<_>>(),
            vec!["C", "M", "G", "N"]
        );
        assert_eq!(readings.last().unwrap().metric, Metric::Npu);
    }
    #[test]
    fn disk_space_is_per_drive_and_temperature_keeps_its_unit() {
        let show = Show {
            disk_space: true,
            temp: true,
            ..Show::default()
        };
        let metrics = Metrics {
            temp: Some(43.0),
            volumes: vec![
                crate::sampler::Volume {
                    label: "C:".into(),
                    used_bytes: 25,
                    total_bytes: 100,
                },
                crate::sampler::Volume {
                    label: "D:".into(),
                    used_bytes: 90,
                    total_bytes: 100,
                },
            ],
            ..Default::default()
        };
        let readings = selected(&metrics, &show);
        assert_eq!(
            readings
                .iter()
                .find(|r| r.metric == Metric::DiskSpace)
                .unwrap()
                .text,
            "S C:25% D:90%"
        );
        assert_eq!(
            readings
                .iter()
                .find(|r| r.metric == Metric::Temperature)
                .unwrap()
                .text,
            "T 43\u{00b0}C"
        );
    }
}
