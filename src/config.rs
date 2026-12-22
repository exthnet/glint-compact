//! Settings that survive a restart: `%APPDATA%\GlintCompact\config.json`.
//!
//! The reader and writer are hand-written. The file holds flat preferences; a
//! serialization crate would add dependencies and binary size for no gain.
//! The reader is deliberately forgiving: a damaged file falls back to the
//! defaults rather than failing to start.

use crate::readout::Order;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    /// The window position, in screen pixels. `None` means "place it above
    /// the tray icon".
    pub position: Option<(i32, i32)>,
    pub show: Show,
    pub ui_scale: i32,
    pub order: Order,
    pub always_on_top: bool,
}

/// Which measurements the window draws (GLINT-KPI-TOGGLE).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Show {
    pub cpu: bool,
    pub memory: bool,
    pub gpu: bool,
    pub npu: bool,
    pub disk_activity: bool,
    pub network: bool,
    pub temp: bool,
    pub disk_space: bool,
}

impl Default for Show {
    /// Default to the four compact utilisation metrics.
    fn default() -> Self {
        Self {
            cpu: true,
            memory: true,
            gpu: true,
            npu: false,
            disk_activity: false,
            network: true,
            temp: false,
            disk_space: false,
        }
    }
}

/// `%APPDATA%\GlintCompact\config.json`, or `None` when `APPDATA` is unset.
pub fn path() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    let mut path = PathBuf::from(appdata);
    path.push("GlintCompact");
    path.push("config.json");
    Some(path)
}

impl Default for Config {
    fn default() -> Self {
        Self {
            position: None,
            show: Show::default(),
            ui_scale: 100,
            order: Order::default(),
            always_on_top: true,
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let Some(path) = path() else {
            return Self::default();
        };
        let Ok(text) = std::fs::read_to_string(&path) else {
            return Self::default();
        };
        Self::parse(&text)
    }

    /// Read the known keys out of a flat JSON object.
    ///
    /// Anything unknown, missing or damaged keeps its default. The parse never
    /// fails, so a bad file cannot stop the app from starting.
    ///
    /// Traces: GLINT-CONFIG-PARSE (canonical spec: specs/glint/spec.md)
    pub fn parse(text: &str) -> Self {
        let position = match (read_int(text, "x"), read_int(text, "y")) {
            (Some(x), Some(y)) => Some((x, y)),
            _ => None,
        };
        let fallback = Show::default();
        let show = Show {
            cpu: read_bool(text, "cpu").unwrap_or(fallback.cpu),
            memory: read_bool(text, "memory").unwrap_or(fallback.memory),
            gpu: read_bool(text, "gpu").unwrap_or(fallback.gpu),
            npu: read_bool(text, "npu").unwrap_or(fallback.npu),
            disk_activity: read_bool(text, "diskActivity").unwrap_or(fallback.disk_activity),
            network: read_bool(text, "network").unwrap_or(fallback.network),
            temp: read_bool(text, "temp").unwrap_or(fallback.temp),
            disk_space: read_bool(text, "diskSpace").unwrap_or(fallback.disk_space),
        };
        let ui_scale = read_int(text, "uiScale").unwrap_or(100).clamp(70, 160);
        let order = read_order(text);
        Self {
            position,
            show,
            ui_scale,
            order,
            always_on_top: read_bool(text, "alwaysOnTop").unwrap_or(true),
        }
    }

    pub fn save(&self) {
        let Some(path) = path() else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&path, self.serialize());
    }

    pub fn serialize(&self) -> String {
        let mut text = String::from("{\n");
        if let Some((x, y)) = self.position {
            text.push_str(&format!("  \"x\": {x},\n  \"y\": {y},\n"));
        }
        let show = self.show;
        text.push_str(&format!(
            "  \"cpu\": {},\n  \"memory\": {},\n  \"gpu\": {},\n  \"npu\": {},\n  \"diskActivity\": {},\n  \"network\": {},\n  \"temp\": {},\n  \"diskSpace\": {}\n",
            show.cpu,
            show.memory,
            show.gpu,
            show.npu,
            show.disk_activity,
            show.network,
            show.temp,
            show.disk_space
        ));
        text = text.trim_end().to_string();
        let order = self
            .order
            .items()
            .iter()
            .map(|m| format!("\"{}\"", m.key()))
            .collect::<Vec<_>>()
            .join(", ");
        text.push_str(&format!(
            ",\n  \"uiScale\": {},\n  \"order\": [{}],\n  \"alwaysOnTop\": {}\n}}\n",
            self.ui_scale, order, self.always_on_top
        ));
        text
    }
}

fn read_order(text: &str) -> Order {
    let Some(values) = value_after(text, "order")
        .and_then(|v| v.strip_prefix('['))
        .and_then(|v| v.split_once(']'))
        .map(|v| v.0)
    else {
        return Order::default();
    };
    Order::from_keys(
        values
            .split(',')
            .filter_map(|v| v.trim().strip_prefix('"').and_then(|v| v.strip_suffix('"'))),
    )
}

/// Find `"key"` and return the text that follows its colon.
fn value_after<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let quoted = format!("\"{key}\"");
    // Metric names also occur as array values in `order`; only accept a key
    // immediately followed by a colon, never an occurrence inside that array.
    text.match_indices(&quoted).find_map(|(at, _)| {
        text[at + quoted.len()..]
            .trim_start()
            .strip_prefix(':')
            .map(str::trim_start)
    })
}

fn read_bool(text: &str, key: &str) -> Option<bool> {
    let value = value_after(text, key)?;
    if value.starts_with("true") {
        Some(true)
    } else if value.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

fn read_int(text: &str, key: &str) -> Option<i32> {
    let value = value_after(text, key)?;
    let end = value
        .char_indices()
        .position(|(index, c)| !(c.is_ascii_digit() || (index == 0 && c == '-')))
        .unwrap_or(value.len());
    value[..end].parse().ok()
}
