use glint::config::Config;

#[test]
fn position_scale_and_visibility_survive_save_format() {
    let config = Config {
        position: Some((-1200, 48)),
        ui_scale: 85,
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
fn extreme_scale_cannot_create_unusable_window() {
    assert_eq!(Config::parse("{\"uiScale\": -100}").ui_scale, 70);
    assert_eq!(Config::parse("{\"uiScale\": 99999}").ui_scale, 160);
    assert_eq!(Config::parse("{\"uiScale\": broken}").ui_scale, 100);
}

#[test]
fn only_requested_metrics_are_enabled_by_default() {
    let show = Config::default().show;
    assert!(show.cpu && show.memory && show.gpu && show.npu);
    assert!(!show.disk_activity && !show.network && !show.temp && !show.disk_space);
}
