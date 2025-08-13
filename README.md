# DoodStream CLI

A Rust command-line tool for interacting with the DoodStream API. This tool allows you to upload files, manage folders, and perform other operations supported by the DoodStream API.

## Features

- Upload local video files to DoodStream
- Clone files
- Remote upload via URL
- Manage folders (create, rename, list)
- Manage files (list, check status, rename, move)
- Search files

## Installation

### From Source

1. Clone the repository:
```bash
git clone https://github.com/yourusername/dood-rs.git
cd dood-rs/doodstream_cli
```

2. Build the project:
```bash
cargo build --release
```

3. The binary will be available at `target/release/doodstream_cli`

## Usage

### API Key

You need a DoodStream API key to use this tool. You can provide it in two ways:

1. As a command-line argument:
```bash
doodstream_cli -a YOUR_API_KEY [COMMAND]
```

2. As an environment variable:
```bash
export DOODSTREAM_API_KEY=YOUR_API_KEY
doodstream_cli [COMMAND]
```

### Commands

#### Upload a File

```bash
doodstream_cli upload /path/to/file.mp4 [--folder-id FOLDER_ID]
```

## Testing

The project includes both unit tests and integration tests.

### Running Unit Tests

To run the unit tests for the library:

```bash
cargo test --lib
```

### Running Integration Tests

To run the integration tests:

```bash
cargo test --test cli_tests
cargo test --test cli_integration
cargo test --test api_tests
```

### Running All Tests

To run all tests:

```bash
cargo test
```

### Tests Requiring API Key

Some tests require a valid DoodStream API key. These tests are marked with `#[ignore]` by default.

To run these tests, set the `DOODSTREAM_API_KEY` environment variable:

```bash
export DOODSTREAM_API_KEY=your_api_key
cargo test -- --ignored
```

## Using as a Library

You can also use this crate as a library in your Rust projects:

```rust
use doodstream_cli::api::DoodstreamAPI;
use std::path::Path;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api = DoodstreamAPI::new("YOUR_API_KEY".to_string());
    
    // Upload a file
    let result = api.upload_file(
        Path::new("/path/to/file.mp4"),
        None, // No folder ID
        Some(Box::new(|uploaded, total| {
            println!("Upload progress: {:.2}%", (uploaded as f64 / total as f64) * 100.0);
        })),
    ).await?;
    
    println!("Upload result: {:?}", result);
    
    Ok(())
}
```

## License

This project is licensed under the MIT License - see the LICENSE file for details.
