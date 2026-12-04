use std::{path::PathBuf, process::Command};
#[test]
fn plan_reports_coordinates_energy_and_unconfirmed_destination_without_consumption() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (index, allowed) in [("0", true), ("1", true), ("2", false)] {
        let result = Command::new(env!("CARGO_BIN_EXE_portal-sim"))
            .current_dir(&root)
            .args([
                "--config",
                "config/network/demo.toml",
                "plan",
                "--destination",
                index,
            ])
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let value: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(value["permitted"], allowed);
        assert!(
            value["navigation_and_energy"]["required_charge_j"]
                .as_f64()
                .unwrap()
                > 0.0
        );
        assert_eq!(
            value["environment_and_target"]["distance_source"],
            "known_virtual_geometry"
        );
    }
}
