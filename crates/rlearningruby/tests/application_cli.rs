use rlearningruby::NEURALRUBY_EXECUTABLE;
use std::{env, fs, process::Command};

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_rlearningruby"))
}

#[test]
fn reports_missing_empty_and_invalid_paths() {
    let mut command = cli();
    command.arg("neuralruby-path");
    let missing = command.env_remove(NEURALRUBY_EXECUTABLE).output().unwrap();
    assert!(!missing.status.success());
    assert!(String::from_utf8_lossy(&missing.stderr).contains(NEURALRUBY_EXECUTABLE));

    let empty = command.env(NEURALRUBY_EXECUTABLE, "").output().unwrap();
    assert!(!empty.status.success());

    let directory = command
        .env(NEURALRUBY_EXECUTABLE, env::temp_dir())
        .output()
        .unwrap();
    assert!(!directory.status.success());
    assert!(String::from_utf8_lossy(&directory.stderr).contains("is not a file"));
}

#[test]
fn resolves_a_relative_executable_without_running_it() {
    let binary = fs::canonicalize(env!("CARGO_BIN_EXE_rlearningruby")).unwrap();
    let output = cli()
        .arg("neuralruby-path")
        .current_dir(binary.parent().unwrap())
        .env(NEURALRUBY_EXECUTABLE, binary.file_name().unwrap())
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        binary.to_string_lossy()
    );
}

#[test]
fn starts_the_configured_executable() {
    let output = cli()
        .args(["neuralruby", "--", "--help"])
        .env(NEURALRUBY_EXECUTABLE, env!("CARGO_BIN_EXE_rlearningruby"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("Usage:"));
}

#[cfg(unix)]
#[test]
fn forwards_arguments_literally_and_preserves_a_child_failure() {
    let output = cli()
        .args([
            "neuralruby",
            "--",
            "-c",
            "printf '%s' \"$1\"; exit 23",
            "fixture",
            "path with spaces; still one argument",
        ])
        .env(NEURALRUBY_EXECUTABLE, "/bin/sh")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(23));
    assert_eq!(output.stdout, b"path with spaces; still one argument");
}
