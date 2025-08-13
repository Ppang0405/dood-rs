use clap::{Parser, Subcommand};
use std::path::PathBuf;
use doodstream_cli::api::DoodstreamAPI;
use std::io::Write;
use log::{error, info};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[arg(short, long, env = "DOODSTREAM_API_KEY", help = "Doodstream API Key")]
    api_key: String,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Upload {
        #[arg(help = "Path to the file to upload")]
        file_path: PathBuf,
        #[arg(long, help = "Folder ID to upload to (optional)")]
        folder_id: Option<String>,
    },
    // Add other commands here as needed
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();

    let cli = Cli::parse();

    let api = DoodstreamAPI::new(cli.api_key);

    match &cli.command {
        Commands::Upload { file_path, folder_id } => {
            if !file_path.exists() {
                error!("Error: File not found: {:?}", file_path);
                return Err(Box::new(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    format!("File not found: {:?}", file_path)
                )) as Box<dyn std::error::Error>);
            }
            info!("Uploading file: {:?}", file_path);
            match api.upload_file(
                file_path,
                folder_id.as_deref(),
                Some(Box::new(|uploaded, total| {
                    let progress = (uploaded as f64 / total as f64) * 100.0;
                    print!("\rUpload progress: {:.2}%", progress);
                    std::io::stdout().flush().unwrap();
                })),
            ).await {
                Ok(result) => {
                    info!("\nUpload complete: {:#?}", result);
                    println!("\nUpload complete.");
                    println!("{:#?}", result);
                },
                Err(e) => {
                    error!("Upload failed: {}", e);
                    return Err(Box::new(std::io::Error::new(
                        std::io::ErrorKind::Other,
                        format!("Upload failed: {}", e)
                    )) as Box<dyn std::error::Error>);
                }
            }
        }
    }

    Ok(())
}
