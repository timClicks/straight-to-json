//! Compile rejected consumers and check that they fail for the intended reason.
#![cfg(feature = "derive")]

use std::fmt::Write as _;
use std::path::PathBuf;
use std::process::Command;

fn diagnostic_contains(diagnostic: &serde_json::Value, expected: &str) -> bool {
    diagnostic["message"]
        .as_str()
        .is_some_and(|message| message.contains(expected))
        || diagnostic["children"].as_array().is_some_and(|children| {
            children
                .iter()
                .any(|child| diagnostic_contains(child, expected))
        })
}

#[test]
fn invalid_consumers_have_actionable_diagnostics() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // Reuse dependencies across cases without contending with this test's
    // parent Cargo invocation. Everything generated stays in the build tree.
    let build = root.join("target/ui");
    let package = build.join("consumer");
    std::fs::create_dir_all(package.join("src/bin")).unwrap();

    let mut manifest = format!(
        "[package]\nname = \"ui-consumer\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\
         publish = false\n\n[workspace]\n\n[dependencies]\n\
         straight_to_json = {{ path = {} }}\n",
        serde_json::to_string(&root.to_string_lossy()).unwrap()
    );
    let mut cases: Vec<_> = std::fs::read_dir(root.join("tests/ui"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect();
    cases.sort();
    assert!(!cases.is_empty(), "no compiler regression cases found");
    for case in &cases {
        let name = case.file_stem().unwrap().to_str().unwrap();
        writeln!(
            manifest,
            "\n[[bin]]\nname = {name:?}\npath = \"src/bin/{name}.rs\""
        )
        .unwrap();
        std::fs::copy(
            case,
            package.join("src/bin").join(case.file_name().unwrap()),
        )
        .unwrap();
    }
    std::fs::write(package.join("Cargo.toml"), manifest).unwrap();

    for case in cases {
        let source = std::fs::read_to_string(&case).unwrap();
        let expected = source
            .lines()
            .find_map(|line| line.strip_prefix("// error: "))
            .expect("each case must name its expected diagnostic");
        let name = case.file_stem().unwrap();
        let output = Command::new(env!("CARGO"))
            .args(["check", "--offline", "--quiet", "--message-format=json"])
            .arg("--manifest-path")
            .arg(package.join("Cargo.toml"))
            .arg("--bin")
            .arg(name)
            .env("CARGO_TARGET_DIR", build.join("target"))
            .output()
            .expect("failed to run Cargo for a compiler regression case");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success(),
            "{} unexpectedly compiled",
            case.display()
        );
        let matching_error = stdout.lines().any(|line| {
            let Ok(message) = serde_json::from_str::<serde_json::Value>(line) else {
                return false;
            };
            message["reason"] == "compiler-message"
                && message["message"]["level"] == "error"
                && diagnostic_contains(&message["message"], expected)
        });
        assert!(
            matching_error,
            "{} failed without expected diagnostic {expected:?}:\n{stdout}\n{stderr}",
            case.display()
        );
    }
}
