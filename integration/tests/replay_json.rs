//! Exercise the public CLI, including stdout framing and failure paths.
use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_arrakis"))
        .arg("--json")
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn seeded_chaos_is_byte_stable_even_with_color_and_html() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("report with spaces.html");
    let first = run(&["chaos", "--seed", "7"]);
    let second = run(&[
        "chaos",
        "--seed",
        "7",
        "--color",
        "always",
        "--html",
        file.to_str().unwrap(),
    ]);
    assert!(first.status.success() && second.status.success());
    assert!(file.metadata().unwrap().len() > 0);
    assert_eq!(first.stdout, second.stdout);
    let v: serde_json::Value = serde_json::from_slice(&first.stdout).unwrap();
    assert_eq!(v["seed"], 7);
    assert_eq!(v["chaos"], true);
    assert_eq!(v["publisher_result"], 775);
    assert_eq!(v["consumer_result"], 775);
    assert_eq!(v["artifact_sha256"].as_str().unwrap().len(), 64);
    assert_eq!(v["capability_revoked"], true);
    assert!(v["consensus"]["crashes"].as_u64().unwrap() > 0);
    assert!(v["push"]["sent"].as_u64().unwrap() > 0);
    assert!(v["fetch"]["sent"].as_u64().unwrap() > 0);
}

#[test]
fn clean_demo_and_failed_expectation_have_distinct_output_contracts() {
    let clean = run(&["demo", "--seed", "19"]);
    assert!(clean.status.success());
    let v: serde_json::Value = serde_json::from_slice(&clean.stdout).unwrap();
    assert_eq!(v["seed"], 19);
    assert_eq!(v["chaos"], false);
    assert_eq!(v["consensus"]["crashes"], 0);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("wrong.ck");
    std::fs::write(&path, "// expect: 2\nfn main() -> i64 { return 1; }").unwrap();
    let bad = run(&["demo", "--program", path.to_str().unwrap()]);
    assert!(!bad.status.success());
    assert!(bad.stdout.is_empty());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("but returned 1"));
}
