use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::NamedTempFile;
use std::io::Write;

#[test]
fn test_cli_no_args() {
    let mut cmd = Command::cargo_bin("doodstream_cli").unwrap();
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("Usage"));
}

#[test]
fn test_cli_help() {
    let mut cmd = Command::cargo_bin("doodstream_cli").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Doodstream API Key"))
        .stdout(predicate::str::contains("Upload"));
}

#[test]
fn test_cli_version() {
    let mut cmd = Command::cargo_bin("doodstream_cli").unwrap();
    cmd.arg("--version")
        .assert()
        .success();
}

#[test]
fn test_cli_missing_api_key() {
    let mut cmd = Command::cargo_bin("doodstream_cli").unwrap();
    cmd.arg("upload")
        .arg("nonexistent_file.txt")
        .assert()
        .failure()
        .stderr(predicate::str::contains("required"));
}

#[test]
fn test_cli_upload_nonexistent_file() {
    let mut cmd = Command::cargo_bin("doodstream_cli").unwrap();
    cmd.arg("-a")
        .arg("dummy_api_key")
        .arg("upload")
        .arg("nonexistent_file.txt")
        .assert()
        .failure()
        .stderr(predicate::str::contains("not found"));
}

#[test]
#[ignore] // This test requires a valid API key
fn test_cli_upload_real_file() {
    // Skip if no API key is provided
    let api_key = match std::env::var("DOODSTREAM_API_KEY") {
        Ok(key) => key,
        Err(_) => return,
    };
    
    // Create a temporary file
    let mut temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, "This is a test file for DoodStream upload").unwrap();
    
    let mut cmd = Command::cargo_bin("doodstream_cli").unwrap();
    cmd.arg("-a")
        .arg(api_key)
        .arg("upload")
        .arg(temp_file.path())
        .assert()
        .success();
}
