use std::{fs, path::PathBuf, process::Command};

#[test]
fn cli_exports_replays_detects_tampering_and_preserves_existing_run() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let temp = std::env::temp_dir().join(format!("portal-cli-workflow-{}", std::process::id()));
    fs::create_dir_all(&temp).unwrap();
    let mut c = portal_core::Config::default();
    c.device.initial_energy_j = c.device.fire_threshold_j;
    c.portal.opening_s = 0.01;
    c.portal.stability_s = 0.05;
    c.portal.collapse_s = 0.01;
    let config = temp.join("config.toml");
    fs::write(&config, c.to_toml().unwrap()).unwrap();
    let output = temp.join("run");
    let invoke = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_portal-sim"))
            .current_dir(&root)
            .args(args)
            .output()
            .unwrap()
    };
    let first = invoke(&[
        "--config",
        config.to_str().unwrap(),
        "simulate",
        "--seconds",
        "0.5",
        "--no-optics",
        "--output",
        output.to_str().unwrap(),
    ]);
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    for name in [
        "run.json",
        "summary.json",
        "trajectory.csv",
        "events.jsonl",
        "stable.png",
        "final.png",
    ] {
        assert!(output.join(name).is_file(), "{name}");
    }
    let csv = fs::read_to_string(output.join("trajectory.csv")).unwrap();
    assert_eq!(csv.lines().count(), 122);
    assert!(csv.lines().all(|line| line.split(',').count() == 20));
    let path = output.join("run.json");
    let replay = invoke(&["replay", path.to_str().unwrap()]);
    assert!(
        replay.status.success(),
        "{}",
        String::from_utf8_lossy(&replay.stderr)
    );
    let before = fs::read(&path).unwrap();
    let second = invoke(&[
        "--config",
        config.to_str().unwrap(),
        "simulate",
        "--seconds",
        "0.5",
        "--no-optics",
        "--output",
        output.to_str().unwrap(),
    ]);
    assert!(!second.status.success());
    assert_eq!(before, fs::read(&path).unwrap());
    let mut manifest: serde_json::Value = serde_json::from_slice(&before).unwrap();
    manifest["expected_final"]["energy_j"] = serde_json::json!(0.0);
    let tampered = temp.join("tampered.json");
    fs::write(&tampered, serde_json::to_vec(&manifest).unwrap()).unwrap();
    assert!(
        !invoke(&["replay", tampered.to_str().unwrap()])
            .status
            .success()
    );
    fs::remove_dir_all(temp).unwrap();
}
