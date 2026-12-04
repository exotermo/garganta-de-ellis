use std::{fs, path::PathBuf, process::Command};
#[test]
fn fluid_demo_exports_dynamic_surface_particles_and_preserves_existing_output() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let temp = std::env::temp_dir().join(format!(
        "portal-fluid-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&temp).unwrap();
    let out = temp.join("demo");
    let invoke = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_portal-sim"))
            .current_dir(&root)
            .args(args)
            .output()
            .unwrap()
    };
    let args = [
        "fluid-demo",
        "--particles",
        "64",
        "--seconds",
        "0.05",
        "--frames",
        "3",
        "--width",
        "160",
        "--height",
        "120",
        "--output",
        out.to_str().unwrap(),
    ];
    let result = invoke(&args);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report = fs::read(out.join("report.json")).unwrap();
    let data: serde_json::Value = serde_json::from_slice(&report).unwrap();
    assert_eq!(data["physical_calibration"], false);
    assert_eq!(data["particles"]["active_particles"], 64);
    assert_eq!(data["particles"]["budget_dropped"], 0);
    assert!(
        data["fluid_pixels_per_frame"]
            .as_array()
            .unwrap()
            .iter()
            .all(|v| v.as_u64().unwrap() > 0)
    );
    assert_ne!(
        fs::read(out.join("surface-0000.png")).unwrap(),
        fs::read(out.join("surface-0002.png")).unwrap()
    );
    assert!(out.join("particles-final.png").is_file());
    assert_eq!(
        fs::read_to_string(out.join("particles-final.csv"))
            .unwrap()
            .lines()
            .count(),
        65
    );
    assert!(!invoke(&args).status.success());
    assert_eq!(report, fs::read(out.join("report.json")).unwrap());
    let invalid = temp.join("invalid");
    assert!(
        !invoke(&[
            "fluid-demo",
            "--particles",
            "0",
            "--output",
            invalid.to_str().unwrap()
        ])
        .status
        .success()
    );
    assert!(!invalid.exists());
    fs::remove_dir_all(temp).unwrap();
}
