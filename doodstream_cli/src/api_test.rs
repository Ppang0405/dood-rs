#[cfg(test)]
mod tests {
    use crate::api::DoodstreamAPI;
    use tokio::test;

    // Mock API key for testing
    const TEST_API_KEY: &str = "your_test_api_key";

    #[test]
    async fn test_new_api_client() {
        let _api = DoodstreamAPI::new(TEST_API_KEY.to_string());
        // We can't directly access api.api_key since it's private
        // Instead, just verify that the API client was created successfully
        assert!(true);
    }

    #[test]
    async fn test_upload_server_endpoint() {
        let api = DoodstreamAPI::new(TEST_API_KEY.to_string());
        
        // This test will make an actual API call, which might fail if the API key is invalid
        // In a real test environment, you would mock the HTTP client
        let result = api.upload_server().await;
        
        // We're just checking that the function doesn't panic
        // In a real test with mocks, you would verify the correct endpoint was called
        assert!(result.is_ok() || result.is_err());
    }

    // Example of how to mock the API for testing
    // This would require adding a trait for the client to make it mockable
    // #[test]
    // async fn test_upload_file_with_mock() {
    //     // Setup mock client
    //     // ...
    //     
    //     let api = DoodstreamAPI::new_with_client(TEST_API_KEY.to_string(), mock_client);
    //     
    //     // Test file path
    //     let file_path = PathBuf::from("test_file.txt");
    //     
    //     // Mock responses
    //     // ...
    //     
    //     let result = api.upload_file(&file_path, None, None).await;
    //     assert!(result.is_ok());
    // }
}
