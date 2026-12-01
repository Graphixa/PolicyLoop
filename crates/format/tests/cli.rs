use std::{fs, io::Write, path::Path, process::Command, time::SystemTime};

#[test]
fn renderer_handoff_is_complete_or_empty() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let executable = env!("CARGO_BIN_EXE_policyloop-format");
    let expected: serde_json::Value =
        serde_json::from_str(include_str!("../../../spikes/typst/example.json")).unwrap();
    let valid = Command::new(executable)
        .arg(expected["title"].as_str().unwrap())
        .arg(root.join("spikes/typst/example.md"))
        .output()
        .unwrap();
    assert!(valid.status.success());
    assert!(valid.stderr.is_empty());
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&valid.stdout).unwrap(),
        expected
    );

    let fixtures: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../tests/fixtures/unsupported-markdown.json"
    ))
    .unwrap();
    let unique = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "policyloop-format-{}-{unique}.md",
        std::process::id()
    ));
    for fixture in fixtures {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        // Put valid content first to detect accidental partial render output.
        writeln!(
            file,
            "# Valid heading\n\n{}",
            fixture["body"].as_str().unwrap()
        )
        .unwrap();
        drop(file);
        let result = Command::new(executable).arg("Policy").arg(&path).output();
        fs::remove_file(&path).unwrap();
        let output = result.unwrap();
        assert!(!output.status.success(), "{}", fixture["name"]);
        assert!(
            output.stdout.is_empty(),
            "Partial JSON for {}",
            fixture["name"]
        );
        assert!(
            !output.stderr.is_empty(),
            "Missing diagnostic for {}",
            fixture["name"]
        );
    }
    let missing = Command::new(executable)
        .arg("Policy")
        .arg(&path)
        .output()
        .unwrap();
    assert!(!missing.status.success());
    assert!(missing.stdout.is_empty());
}
