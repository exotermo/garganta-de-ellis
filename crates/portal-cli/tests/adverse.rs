use std::{fs, path::PathBuf, process::Command};

#[test]
fn adverse_profiles_report_conditions_block_without_consumption_and_replay_gusts() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let temp = std::env::temp_dir().join(format!(
        "portal-adverse-{}-{}",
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
    for (profile, permitted, reason) in [
        ("rain-wind", true, None),
        ("indoor", true, None),
        ("heat", false, Some("temperature_outside_envelope")),
        ("snow", false, Some("precipitation_outside_envelope")),
        ("fog", false, Some("visibility_insufficient")),
        ("blocked", false, Some("target_occluded")),
        ("far-target", false, Some("target_too_far")),
        ("strong-wind", false, Some("wind_outside_envelope")),
        ("no-solid", false, Some("no_solid_target")),
    ] {
        let path = format!("config/adverse/{profile}.toml");
        let output = invoke(&["conditions", "--config", &path, "--at", "0.3"]);
        assert!(
            output.status.success(),
            "{profile}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(result["permitted"], permitted, "{profile}");
        assert_eq!(result["policy_enabled"], true);
        if let Some(reason) = reason {
            assert!(
                result["reasons"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|r| r == reason),
                "{profile}"
            );
        }
        if profile == "blocked" {
            assert_eq!(result["first_solid"]["distance_m"], 2.0);
        }
        if profile == "no-solid" {
            assert!(result["first_solid"].is_null());
        }
    }
    for profile in ["rain-wind", "blocked"] {
        let out = temp.join(profile);
        let path = format!("config/adverse/{profile}.toml");
        let result = invoke(&[
            "--config",
            &path,
            "simulate",
            "--seconds",
            "4",
            "--no-optics",
            "--output",
            out.to_str().unwrap(),
        ]);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(
            invoke(&["replay", out.join("run.json").to_str().unwrap()])
                .status
                .success()
        );
        let manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(out.join("run.json")).unwrap()).unwrap();
        if profile == "blocked" {
            assert_eq!(manifest["expected_final"]["shots_fired"], 0);
            assert_eq!(manifest["expected_final"]["energy_j"], 0.0);
            assert_eq!(manifest["expected_final"]["state"], "IDLE");
        } else {
            assert_eq!(manifest["expected_final"]["shots_fired"], 1);
        }
    }
    let invalid = invoke(&["conditions", "--at", "NaN"]);
    assert!(!invalid.status.success());
    fs::remove_dir_all(temp).unwrap();
}
