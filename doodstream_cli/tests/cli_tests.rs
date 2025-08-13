use std::process::Command;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::env;

// Helper function to create a temporary test file
fn create_test_file(name: &str, content: &[u8]) -> PathBuf {
    let mut path = env::temp_dir();
    path.push(name);
    
    let mut file = File::create(&path).expect("Failed to create test file");
    file.write_all(content).expect("Failed to write to test file");
    
    path
}

#[test]
fn test_cli_help() {
    let output = Command::new("cargo")
        .arg("run")
        .arg("--")
        .arg("--help")
        .output()
        .expect("Failed to execute command");

    let stdout = String::from_utf8_lossy(&output.stdout);
    
    // Check that the help output contains expected text
    assert!(stdout.contains("Doodstream API Key"));
    assert!(stdout.contains("Upload"));
}

#[test]
#[ignore] // Ignore by default as it requires a real API key
fn test_cli_upload() {
    // This test requires a real API key to be set in the environment
    let api_key = match env::var("DOODSTREAM_API_KEY") {
        Ok(key) => key,
        Err(_) => {
            println!("Skipping test_cli_upload: DOODSTREAM_API_KEY not set");
            return;
        }
    };

    // Create a small test file
    let test_file = create_test_file("doodstream_test.txt", b"This is a test file for DoodStream upload");
    
    let output = Command::new("cargo")
        .arg("run")
        .arg("--")
        .arg("-a")
        .arg(&api_key)
        .arg("upload")
        .arg(test_file.to_str().unwrap())
        .output()
        .expect("Failed to execute command");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    
    println!("STDOUT: {}", stdout);
    println!("STDERR: {}", stderr);
    
    // Check for successful upload (this is a basic check, you might want to add more specific assertions)
    assert!(stdout.contains("Upload complete") || stderr.contains("Upload progress"));
}
