use doodstream_cli::api::DoodstreamAPI;

// These tests require an actual API key to run
// You can set the DOODSTREAM_API_KEY environment variable to run them
// Otherwise, they will be skipped

#[tokio::test]
async fn test_upload_server() {
    let api_key = match std::env::var("DOODSTREAM_API_KEY") {
        Ok(key) => key,
        Err(_) => {
            println!("Skipping test_upload_server: DOODSTREAM_API_KEY not set");
            return;
        }
    };

    let api = DoodstreamAPI::new(api_key);
    let result = api.upload_server().await;
    
    println!("Upload server result: {:?}", result);
    assert!(result.is_ok());
    
    let response = result.unwrap();
    assert_eq!(response.status, 200);
    assert!(response.result.is_some());
}

#[tokio::test]
#[ignore] // This test will actually upload a file, so we ignore it by default
async fn test_upload_file() {
    let api_key = match std::env::var("DOODSTREAM_API_KEY") {
        Ok(key) => key,
        Err(_) => {
            println!("Skipping test_upload_file: DOODSTREAM_API_KEY not set");
            return;
        }
    };

    // Create a temporary test file
    let mut test_file_path = std::env::temp_dir();
    test_file_path.push("doodstream_test_upload.txt");
    
    let content = b"This is a test file for DoodStream upload";
    std::fs::write(&test_file_path, content).expect("Failed to write test file");
    
    let api = DoodstreamAPI::new(api_key);
    
    // Progress callback for testing
    let progress_callback = Box::new(|uploaded: u64, total: u64| {
        println!("Upload progress: {}/{} ({:.2}%)", uploaded, total, (uploaded as f64 / total as f64) * 100.0);
    });
    
    let result = api.upload_file(
        &test_file_path,
        None, // No folder ID
        Some(progress_callback)
    ).await;
    
    println!("Upload result: {:?}", result);
    assert!(result.is_ok());
    
    // Clean up the test file
    std::fs::remove_file(test_file_path).ok();
}

#[tokio::test]
async fn test_list_contents() {
    let api_key = match std::env::var("DOODSTREAM_API_KEY") {
        Ok(key) => key,
        Err(_) => {
            println!("Skipping test_list_contents: DOODSTREAM_API_KEY not set");
            return;
        }
    };

    let api = DoodstreamAPI::new(api_key);
    let result = api.list_contents(None).await;
    
    println!("List contents result: {:?}", result);
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_list_files() {
    let api_key = match std::env::var("DOODSTREAM_API_KEY") {
        Ok(key) => key,
        Err(_) => {
            println!("Skipping test_list_files: DOODSTREAM_API_KEY not set");
            return;
        }
    };

    let api = DoodstreamAPI::new(api_key);
    let result = api.list_files(Some(1), Some(10), None, None).await;
    
    println!("List files result: {:?}", result);
    assert!(result.is_ok());
}
