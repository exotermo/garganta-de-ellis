use portal_core::Config;

#[test]
fn rift_settings_default_and_validation_are_independent_of_physics() {
    let default = Config::from_toml("").unwrap();
    assert!(default.render.rift.enabled);
    for invalid in [
        "strength=-1",
        "strength=nan",
        "core_radius=0",
        "falloff_radius=0.5",
        "twist=inf",
        "ripple=1",
        "slit_width_ratio=0",
        "depth=2",
        "unknown=1",
    ] {
        assert!(
            Config::from_toml(&format!("[render.rift]\n{invalid}\n")).is_err(),
            "{invalid}"
        );
    }
    let configured = Config::from_toml("[render.rift]\nenabled=false\nstrength=0.3\n").unwrap();
    assert!(!configured.render.rift.enabled);
    assert_eq!(default.simulation.step_s, configured.simulation.step_s);
    assert_eq!(default.fluid.shot_ml, configured.fluid.shot_ml);
    assert_eq!(
        default.device.fire_threshold_j,
        configured.device.fire_threshold_j
    );
}
