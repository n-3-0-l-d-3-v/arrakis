use std::{fs, process::Command};

fn refuses(args: &[&str], reason: &str) {
    let out = Command::new(env!("CARGO_BIN_EXE_arrakis"))
        .arg("--json")
        .args(args)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(out.stdout.is_empty());
    assert!(err.contains(reason), "{err}");
}

#[test]
fn oversized_and_invalid_inputs_fail_before_execution() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.ck");
    let file = path.to_str().unwrap();
    fs::write(&path, [0xff]).unwrap();
    refuses(&["run", file], "UTF-8");
    fs::File::create(&path)
        .unwrap()
        .set_len((1 << 20) + 1)
        .unwrap();
    refuses(&["run", file], "1 MiB");
    fs::File::create(&path)
        .unwrap()
        .set_len((16 << 20) + 1)
        .unwrap();
    refuses(&["inspect", file], "16 MiB");
    refuses(
        &["open", file, "--mem-size", &usize::MAX.to_string()],
        "64 MiB",
    );
}

#[test]
fn step_trap_is_distinct_from_invalid_container_and_can_be_retried() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("program.svg");
    let file = path.to_str().unwrap();
    fs::write(&path, "<svg/>").unwrap();
    refuses(&["open", file], "refused");
    let src = dir.path().join("main.ck");
    fs::write(&src, "fn main() -> i64 { return 42; }").unwrap();
    let cli = || Command::new(env!("CARGO_BIN_EXE_arrakis"));
    assert!(cli()
        .arg("pack")
        .arg(src)
        .args(["-o", file])
        .output()
        .unwrap()
        .status
        .success());
    refuses(&["open", file, "--step-budget", "1"], "sandbox stopped");
    let out = cli().args(["--json", "open", file]).output().unwrap();
    assert!(out.status.success());
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap()["returned"],
        42
    );
}

#[test]
fn json_never_emits_text_or_a_failed_expectation_as_success() {
    for command in ["examples", "sabotage"] {
        refuses(&[command], "--json supports");
    }
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("wrong.ck");
    fs::write(&src, "// expect: 1\nfn main() -> i64 { return 42; }").unwrap();
    refuses(&["run", src.to_str().unwrap()], "returned 42");
    refuses(&["chaos", "--loss", "NaN"], "--loss");
}
