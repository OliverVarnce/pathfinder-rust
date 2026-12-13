//! Integration tests: they run the built binary.

use std::path::PathBuf;
use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pathfinder"))
        .args(args)
        .output()
        .expect("failed to run pathfinder")
}

/// Runs the program on a temporary file with the given contents.
fn run_with(name: &str, content: &str) -> (Output, String) {
    let file: PathBuf = [env!("CARGO_TARGET_TMPDIR"), name].iter().collect();
    std::fs::write(&file, content).unwrap();
    let file = file.to_str().unwrap().to_string();
    (run(&[&file]), file)
}

fn assert_failure(out: &Output, message: &str) {
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert_eq!(String::from_utf8_lossy(&out.stderr), format!("{message}\n"));
}

#[test]
fn requires_exactly_one_argument() {
    assert_failure(&run(&[]), "usage: ./pathfinder [filename]");
    assert_failure(&run(&["a", "b"]), "usage: ./pathfinder [filename]");
}

#[test]
fn reports_missing_file() {
    assert_failure(
        &run(&["no-such-file"]),
        "error: file no-such-file does not exist",
    );
}

#[test]
fn reports_empty_file() {
    let (out, file) = run_with("empty.txt", "");
    assert_failure(&out, &format!("error: file {file} is empty"));
}

#[test]
fn reports_parse_error() {
    let (out, _) = run_with("bad.txt", "2\nA-B\n");
    assert_failure(&out, "error: line 2 is not valid");
}

#[test]
fn prints_shortest_paths() {
    let (out, _) = run_with("ok.txt", "2\nA-B,5\n");
    let line = "=".repeat(40);
    assert!(out.status.success());
    assert!(out.stderr.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("{line}\nPath: A -> B\nRoute: A -> B\nDistance: 5\n{line}\n")
    );
}
