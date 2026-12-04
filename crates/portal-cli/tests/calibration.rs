use std::{fs, path::PathBuf, process::Command};

#[test]
fn calibration_exports_reproduces_preserves_and_reports_rejection() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let temp = std::env::temp_dir().join(format!(
        "portal-calibration-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&temp).unwrap();
    let invoke = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_portal-sim"))
            .current_dir(&root)
            .args(args)
            .output()
            .unwrap()
    };
    let original_config = fs::read(root.join("config/default.toml")).unwrap();
    let demo = temp.join("demo");
    let demo = demo.to_str().unwrap();
    let first = invoke(&["calibration-demo", "--output", demo]);
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let demo = PathBuf::from(demo);
    for name in [
        "candidate.toml",
        "base.toml",
        "report.json",
        "residuals.csv",
        "observations.json",
        "execution.json",
        "synthetic-truth.toml",
    ] {
        assert!(demo.join(name).is_file(), "{name}");
    }
    let before = fs::read(demo.join("candidate.toml")).unwrap();
    let candidate = portal_core::Config::from_toml(std::str::from_utf8(&before).unwrap()).unwrap();
    assert!((candidate.fluid.muzzle_speed_m_s - 46.0).abs() < 0.03);
    let report: serde_json::Value =
        serde_json::from_slice(&fs::read(demo.join("report.json")).unwrap()).unwrap();
    assert_eq!(report["data_origin"], "synthetic");
    assert_eq!(report["experimental_calibration"], false);
    assert_eq!(
        fs::read_to_string(demo.join("residuals.csv"))
            .unwrap()
            .lines()
            .count(),
        61
    );
    assert!(
        invoke(&[
            "--config",
            demo.join("candidate.toml").to_str().unwrap(),
            "check"
        ])
        .status
        .success()
    );
    assert!(
        !invoke(&["calibration-demo", "--output", demo.to_str().unwrap()])
            .status
            .success()
    );
    assert_eq!(before, fs::read(demo.join("candidate.toml")).unwrap());
    let repeat = temp.join("repeat");
    let result = invoke(&[
        "--config",
        demo.join("base.toml").to_str().unwrap(),
        "calibrate",
        "--data",
        demo.join("observations.json").to_str().unwrap(),
        "--output",
        repeat.to_str().unwrap(),
    ]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(before, fs::read(repeat.join("candidate.toml")).unwrap());
    let rejected = temp.join("rejected");
    assert!(
        !invoke(&[
            "calibrate",
            "--data",
            demo.join("observations.json").to_str().unwrap(),
            "--output",
            rejected.to_str().unwrap(),
            "--max-validation-rmse-m",
            "0.000001"
        ])
        .status
        .success()
    );
    let rejection: serde_json::Value =
        serde_json::from_slice(&fs::read(rejected.join("report.json")).unwrap()).unwrap();
    assert_eq!(rejection["acceptance_passed"], false);
    assert!(
        fs::read_to_string(rejected.join("candidate.toml"))
            .unwrap()
            .contains("acceptance_passed=false")
    );
    let invalid = temp.join("invalid.json");
    fs::write(&invalid, r#"{"schema_version":1,"shots":[]}"#).unwrap();
    let invalid_output = temp.join("invalid");
    assert!(
        !invoke(&[
            "calibrate",
            "--data",
            invalid.to_str().unwrap(),
            "--output",
            invalid_output.to_str().unwrap()
        ])
        .status
        .success()
    );
    assert!(!invalid_output.exists());
    assert_eq!(
        original_config,
        fs::read(root.join("config/default.toml")).unwrap()
    );
    fs::remove_dir_all(temp).unwrap();
}
