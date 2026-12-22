use glint::config::Config;

#[test]
fn position_scale_and_visibility_survive_save_format() {
    let config = Config {
        position: Some((-1200, 48)),
        ui_scale: 85,
        always_on_top: false,
        order: Default::default(),
        show: glint::config::Show {
            memory: false,
            ..Default::default()
        },
    };
    assert_eq!(Config::parse(&config.serialize()), config);
}

#[test]
fn corrupt_or_missing_preferences_keep_usable_defaults() {
    for text in ["", "not json", "{}", "{\"x\":"] {
        assert_eq!(Config::parse(text), Config::default());
    }
    assert_eq!(Config::parse("{\"x\": -200}").position, None);
}

#[test]
fn topmost_preference_defaults_on_and_survives_restart() {
    for text in ["{}", r#"{"alwaysOnTop":null}"#] {
        assert!(Config::parse(text).always_on_top);
    }
    for enabled in [false, true] {
        let config = Config::parse(&format!(r#"{{"alwaysOnTop":{enabled}}}"#));
        assert_eq!(config.always_on_top, enabled);
        assert_eq!(Config::parse(&config.serialize()), config);
    }
}

#[test]
fn extreme_scale_cannot_create_unusable_window() {
    assert_eq!(Config::parse("{\"uiScale\": -100}").ui_scale, 70);
    assert_eq!(Config::parse("{\"uiScale\": 99999}").ui_scale, 160);
    assert_eq!(Config::parse("{\"uiScale\": broken}").ui_scale, 100);
}

#[test]
fn only_requested_metrics_are_enabled_by_default() {
    let show = Config::default().show;
    assert!(show.cpu && show.memory && show.gpu && show.network);
    assert!(!show.npu && !show.disk_activity && !show.temp && !show.disk_space);
}

#[test]
fn custom_order_and_selection_survive_save_format() {
    let config =
        Config::parse(r#"{"npu":true,"network":false,"order":["npu","gpu","cpu","memory"]}"#);
    assert_eq!(Config::parse(&config.serialize()), config);
    assert!(config.show.npu && !config.show.network);
    assert_eq!(config.order.items()[0], glint::readout::Metric::Npu);
}

#[test]
fn order_array_before_visibility_keys_does_not_override_selected_items() {
    let config = Config::parse(
        r#"{"order":["npu","network","cpu"],"cpu":false,"network":false,"npu":true}"#,
    );
    assert!(!config.show.cpu && !config.show.network && config.show.npu);
    assert_eq!(Config::parse(&config.serialize()), config);
}

#[test]
fn partial_duplicate_or_unknown_order_is_repaired_to_a_complete_permutation() {
    use glint::readout::Metric;
    let config = Config::parse(r#"{"order":["npu","npu","not-a-metric","cpu"]}"#);
    assert_eq!(
        config.order.items(),
        &[
            Metric::Npu,
            Metric::Cpu,
            Metric::Memory,
            Metric::Gpu,
            Metric::Network,
            Metric::Disk,
            Metric::Temperature,
            Metric::DiskSpace
        ]
    );
    for metric in Metric::ALL {
        assert_eq!(
            config
                .order
                .items()
                .iter()
                .filter(|m| **m == metric)
                .count(),
            1
        );
    }
}

#[test]
fn old_or_malformed_preferences_keep_default_order_without_resetting_selection() {
    use glint::readout::Order;
    for text in [
        r#"{"npu":true,"network":false}"#,
        r#"{"npu":true,"network":false,"order":5}"#,
        r#"{"npu":true,"network":false,"order":["npu"}"#,
    ] {
        let config = Config::parse(text);
        assert_eq!(config.order, Order::default());
        assert!(config.show.npu && !config.show.network);
    }
}
