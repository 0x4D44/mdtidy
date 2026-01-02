use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::tempdir;

#[allow(deprecated)]
fn mdtidy() -> Command {
    Command::cargo_bin("mdtidy").unwrap()
}

#[test]
fn cli_help_exits_zero() {
    mdtidy().arg("--help").assert().success();
}

#[test]
fn cli_version_exits_zero() {
    mdtidy().arg("--version").assert().success();
}

#[test]
fn cli_help_contains_usage_info() {
    mdtidy()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Usage:"))
        .stdout(predicate::str::contains("--recursive"))
        .stdout(predicate::str::contains("--dry-run"));
}

#[test]
fn cli_version_contains_package_name() {
    mdtidy()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("mdtidy"));
}

#[test]
fn cli_scan_empty_directory() {
    let dir = tempdir().unwrap();
    mdtidy()
        .arg(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "No files with invalid names found",
        ));
}

#[test]
fn cli_scan_directory_with_normal_files() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("normal.txt"), "content").unwrap();
    fs::write(dir.path().join("another.rs"), "fn main() {}").unwrap();

    mdtidy()
        .arg(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "No files with invalid names found",
        ));
}

#[test]
fn cli_dry_run_flag_works() {
    let dir = tempdir().unwrap();

    mdtidy().arg("-n").arg(dir.path()).assert().success();
}

#[test]
fn cli_recursive_flag_works() {
    let dir = tempdir().unwrap();
    let subdir = dir.path().join("subdir");
    fs::create_dir(&subdir).unwrap();
    fs::write(subdir.join("file.txt"), "content").unwrap();

    mdtidy()
        .arg("-r")
        .arg(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "No files with invalid names found",
        ));
}

#[test]
fn cli_no_header_suppresses_header() {
    let dir = tempdir().unwrap();

    mdtidy()
        .arg("--no-header")
        .arg(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::starts_with("mdtidy v").not());
}

#[test]
fn cli_color_never_works() {
    let dir = tempdir().unwrap();

    mdtidy()
        .arg("--color=never")
        .arg(dir.path())
        .assert()
        .success()
        // No ANSI escape codes should be present
        .stdout(predicate::str::contains("\x1b").not());
}

#[test]
fn cli_nonexistent_directory_fails() {
    mdtidy()
        .arg("/nonexistent/path/that/should/not/exist")
        .assert()
        .failure();
}

#[test]
fn cli_multiple_flags_combined() {
    let dir = tempdir().unwrap();

    mdtidy()
        .args(["-r", "-n", "--no-header", "--color=never"])
        .arg(dir.path())
        .assert()
        .success();
}

#[test]
fn cli_output_shows_scanning_message() {
    let dir = tempdir().unwrap();

    mdtidy()
        .arg(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("Scanning:"));
}

#[test]
fn cli_recursive_with_nested_dirs() {
    let dir = tempdir().unwrap();
    let level1 = dir.path().join("level1");
    let level2 = level1.join("level2");
    fs::create_dir_all(&level2).unwrap();
    fs::write(level2.join("deep.txt"), "content").unwrap();

    mdtidy()
        .arg("-r")
        .arg(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("(recursive)"));
}

#[test]
fn cli_header_shows_version() {
    let dir = tempdir().unwrap();

    mdtidy()
        .arg("--color=never")
        .arg(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("mdtidy v"));
}

#[test]
fn cli_color_always_forces_color() {
    let dir = tempdir().unwrap();

    // With --color=always, output should contain ANSI codes even when not a TTY
    let output = mdtidy()
        .arg("--color=always")
        .arg(dir.path())
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&output.stdout);
    // The header should have ANSI codes when color=always
    assert!(
        stdout.contains('\x1b'),
        "Expected ANSI codes with --color=always"
    );
}

#[test]
fn cli_short_help_works() {
    mdtidy()
        .arg("-h")
        .assert()
        .success()
        .stdout(predicate::str::contains("Usage:"));
}

#[test]
fn cli_short_version_works() {
    mdtidy()
        .arg("-V")
        .assert()
        .success()
        .stdout(predicate::str::contains("mdtidy"));
}

#[test]
fn cli_with_current_dir_default() {
    // Test with no path argument (uses current directory)
    let dir = tempdir().unwrap();

    mdtidy()
        .current_dir(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "No files with invalid names found",
        ));
}

#[test]
fn cli_dry_run_with_no_header() {
    let dir = tempdir().unwrap();

    mdtidy()
        .args(["-n", "--no-header"])
        .arg(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::starts_with("Scanning:"));
}
