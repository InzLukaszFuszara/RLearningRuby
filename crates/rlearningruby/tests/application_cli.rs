use std::process::Command;

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_rlearningruby"))
}

#[test]
fn help_lists_the_two_diagnostics() {
    let output = cli().arg("--help").output().unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("compatibility|benchmark"));
}

#[test]
fn rejects_unrecognized_commands() {
    let output = cli().arg("training-script.rb").output().unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Usage:"));
}

#[test]
fn missing_ruby_path_is_reported() {
    let output = cli()
        .arg("compatibility")
        .env("RLEARNINGRUBY_RUBY", "")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("could not start"));
}
