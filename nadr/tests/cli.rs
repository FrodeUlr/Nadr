use assert_cmd::Command;
use nadr_shared::constants::ERROR_VENV_NOT_EXISTS;
use predicates::prelude::*;

#[test]
fn test_cli_output_help() {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_nadr"));
    cmd.arg("--help")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .assert()
        .success()
        .stdout(predicate::str::contains("Usage: nadr"))
        .stdout(predicate::str::contains("Nadr means “snake” in Old Norse"))
        .stdout(predicate::str::contains(
            "A simple CLI to manage Python virtual enviroonments using Astral UV",
        ));
}

#[test]
fn test_complete_bash_uses_nadr_command() {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_nadr"));
    cmd.args(["complete", "bash"])
        .assert()
        .success()
        .stdout(predicate::str::contains("complete -F _nadr"))
        .stdout(predicate::str::contains(" nadr"));
}

#[test]
fn test_cli_output_version() {
    let version = env!("CARGO_PKG_VERSION");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_nadr"));
    cmd.arg("--version")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .assert()
        .success()
        .stdout(predicate::str::contains(format!("nadr {}", version)));
}

#[test]
fn test_cli_output_check() {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_nadr"));
    cmd.args(["uv", "check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .assert()
        .success()
        .stderr(predicate::str::contains(
            "Checking if Astral UV is installed and configured...",
        ));
}

#[test]
fn test_cli_output_activate() {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_nadr"));
    cmd.args(["venv", "activate"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .assert()
        .success()
        .stderr(predicate::str::contains("virtual environment"));
}

#[test]
fn test_cli_output_delete() {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_nadr"));
    cmd.args(["venv", "delete"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .assert()
        .success()
        .stderr(predicate::str::contains("virtual environment"));
}

#[test]
fn test_cli_output_delete_name() {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_nadr"));
    cmd.args(["venv", "delete", "myvenv"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .assert()
        .success()
        .stderr(predicate::str::contains(ERROR_VENV_NOT_EXISTS));
}

#[test]
fn test_cli_output_activate_name() {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_nadr"));
    cmd.args(["venv", "activate", "myvenv"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .assert()
        .success()
        .stderr(predicate::str::contains(ERROR_VENV_NOT_EXISTS));
}

/// Verifies that `nadr complete powershell` outputs only the completion
/// script to stdout, with no diagnostic messages prepended.  PowerShell
/// requires `using` statements to be the very first lines of a script, so
/// stdout must not contain any diagnostic messages before "using namespace".
#[test]
fn test_complete_powershell_output_starts_with_using() {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_nadr"));
    cmd.args(["complete", "powershell"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .assert()
        .success()
        .stdout(predicate::str::contains("Settings.toml is invalid, using defaults").not())
        .stdout(predicate::str::contains("Creating venvs folder").not())
        .stdout(predicate::str::is_match(r"^\s*using namespace").unwrap());
}
