use std::{path::PathBuf, process::Command};
#[test]
fn aim_reports_a_converged_solution_real_energy_and_saves_the_screen() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = std::env::temp_dir().join(format!("portal-aim-{}.png", std::process::id()));
    let _ = std::fs::remove_file(&output);
    let run = |args: &[&str]| {
        let result = Command::new(env!("CARGO_BIN_EXE_portal-sim"))
            .current_dir(&root)
            .args(args)
            .output()
            .unwrap();
        (result.status.success(), result.stdout, result.stderr)
    };
    let display = output.to_str().unwrap();
    let (ok, stdout, stderr) = run(&[
        "--config",
        "config/handheld/co2.toml",
        "aim",
        "--from",
        "0.2,1.42,0.55",
        "--to",
        "-0.3,1.6,4",
        "--destination",
        "1",
        "--display",
        display,
    ]);
    assert!(ok, "{}", String::from_utf8_lossy(&stderr));
    let v: serde_json::Value = serde_json::from_slice(&stdout).unwrap();
    assert_eq!(v["fire_solution"]["converged"], true);
    // co2.toml levels the aperture with the exit centre: a 1.6 m sight is lowered.
    assert_eq!(v["fire_solution"]["levelled"], true);
    assert!(
        (v["fire_solution"]["target_m"]["y"].as_f64().unwrap() - 1.249_392_124_27).abs() < 1e-9
    );
    assert!(v["fire_solution"]["elevation_rad"].as_f64().unwrap() < 0.0);
    assert_eq!(v["scan"]["body_fits"], true);
    assert_eq!(v["real_launch_energy"]["kind"], "co2");
    assert!((v["muzzle_speed_m_s"].as_f64().unwrap() - 38.783_587_594).abs() < 1e-6);
    assert_eq!(v["navigation"]["name"], "BETA");
    assert_eq!(v["scan"]["portal_fits"], true);
    let png = std::fs::read(&output).unwrap();
    assert_eq!(&png[1..4], b"PNG");
    // 300×300: width and height in the IHDR chunk.
    assert_eq!(&png[16..24], &[0, 0, 1, 44, 0, 0, 1, 44]);
    std::fs::remove_file(&output).unwrap();
    // A muzzle below the ground is rejected instead of silently corrected.
    let (ok, _, stderr) = run(&[
        "--config",
        "config/handheld/spring.toml",
        "aim",
        "--from",
        "0,-0.5,0",
    ]);
    assert!(!ok);
    assert!(String::from_utf8_lossy(&stderr).contains("invalid_aim"));
}
