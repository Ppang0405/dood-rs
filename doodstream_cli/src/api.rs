use reqwest::{Client, multipart, Error as ReqwestError};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use tokio::io::{AsyncRead, ReadBuf};
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio_util::io::ReaderStream;
use std::error::Error;
use std::fmt;

#[derive(Debug)]
struct DoodError(String);

impl fmt::Display for DoodError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Error for DoodError {}

const BASE_URL: &str = "https://doodapi.com/api/";

#[derive(Debug, Deserialize, Serialize)]
pub struct ApiResponse<T> {
    pub status: i32,
    pub msg: String,
    pub result: Option<T>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UploadServer {
    pub server: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UploadResult {
    pub filecode: String,
    pub thumbnail: String,
    pub title: String,
    pub url: String,
}

pub struct DoodstreamAPI {
    api_key: String,
    client: Client,
}

// Custom reader for progress tracking
struct ProgressReader<R, F> {
    inner: R,
    progress_callback: F,
    bytes_read: u64,
    total_bytes: u64,
}

impl<R: AsyncRead + Unpin, F: Fn(u64, u64) + Send + Sync + 'static + Unpin> AsyncRead for ProgressReader<R, F> {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        let this = self.get_mut();
        let total_bytes = this.total_bytes;

        let filled_before = buf.filled().len() as u64;

        match Pin::new(&mut this.inner).poll_read(cx, buf) {
            Poll::Ready(Ok(())) => {
                let filled_after = buf.filled().len() as u64;
                let newly_read = filled_after - filled_before;
                this.bytes_read += newly_read;
                (this.progress_callback)(this.bytes_read, total_bytes);
                Poll::Ready(Ok(()))
            }
            Poll::Ready(Err(e)) => Poll::Ready(Err(e)),
            Poll::Pending => Poll::Pending,
        }
    }
}

impl DoodstreamAPI {
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            client: Client::new(),
        }
    }

    async fn _make_request<T: for<'de> Deserialize<'de>>(
        &self,
        method: reqwest::Method,
        endpoint: &str,
        params: Option<HashMap<&str, String>>,
    ) -> Result<ApiResponse<T>, ReqwestError> {
        let url = format!("{}{}", BASE_URL, endpoint);
        let mut request = self.client.request(method, &url);

        let mut query_params = HashMap::new();
        query_params.insert("key", self.api_key.clone());
        if let Some(p) = params {
            query_params.extend(p);
        }
        request = request.query(&query_params);

        let response = request.send().await?;
        response.error_for_status()?.json::<ApiResponse<T>>().await
    }

    pub async fn upload_server(&self) -> Result<ApiResponse<String>, ReqwestError> {
        self._make_request(reqwest::Method::GET, "upload/server", None).await
    }

    // Helper function to create a DoodError
    fn create_error<E: std::fmt::Display>(err: E) -> DoodError {
        DoodError(err.to_string())
    }

    pub async fn upload_file(
        &self,
        file_path: &Path,
        fld_id: Option<&str>,
        progress_callback: Option<Box<dyn Fn(u64, u64) + Send + Sync>>,
    ) -> Result<serde_json::Value, Box<dyn Error>> {
        let server_response = match self.upload_server().await {
            Ok(resp) => resp,
            Err(e) => return Err(Box::new(Self::create_error(e))),
        };
        
        if server_response.status != 200 || server_response.result.is_none() {
            return Err(Box::new(Self::create_error(
                format!("Failed to get upload server: {}", server_response.msg)
            )));
        }

        let upload_url = server_response.result.unwrap();
        let file_name = file_path.file_name()
            .and_then(|name| name.to_str())
            .map(|s| s.to_string())
            .ok_or_else(|| Box::new(Self::create_error("Invalid file name")))?;

        // Handle I/O errors
        let file = tokio::fs::File::open(file_path).await
            .map_err(|e| Box::new(Self::create_error(format!("Failed to open file: {}", e))))?;
        
        let file_size = file.metadata().await
            .map_err(|e| Box::new(Self::create_error(format!("Failed to get file metadata: {}", e))))?.len();

        let file_stream = if let Some(callback) = progress_callback {
            let reader = ProgressReader {
                inner: file,
                progress_callback: callback,
                bytes_read: 0,
                total_bytes: file_size,
            };
            let stream = ReaderStream::new(reader);
            reqwest::Body::wrap_stream(stream)
        } else {
            let stream = ReaderStream::new(file);
            reqwest::Body::wrap_stream(stream)
        };

        let form_result = multipart::Form::new()
            .text("api_key", self.api_key.clone())
            .part("file", multipart::Part::stream(file_stream)
                .file_name(file_name)
                .mime_str("application/octet-stream")
                .map_err(|e| Box::new(Self::create_error(e)))?);

        let mut form = form_result;
        if let Some(id) = fld_id {
            form = form.text("fld_id", id.to_string());
        }

        let client = &self.client;
        let request = client.post(&upload_url).multipart(form);

        let response = request.send().await
            .map_err(|e| Box::new(Self::create_error(e)))?;
        
        let status_response = response.error_for_status()
            .map_err(|e| Box::new(Self::create_error(e)))?;
            
        Ok(status_response.json::<serde_json::Value>().await
            .map_err(|e| Box::new(Self::create_error(e)))?) 
    }

    pub async fn clone_file(&self, file_code: &str, fld_id: Option<&str>) -> Result<serde_json::Value, ReqwestError> {
        let mut params = HashMap::new();
        params.insert("file_code", file_code.to_string());
        if let Some(id) = fld_id {
            params.insert("fld_id", id.to_string());
        }
        self._make_request::<serde_json::Value>(reqwest::Method::GET, "file/clone", Some(params)).await.map(|r| serde_json::to_value(r).unwrap())
    }

    pub async fn remote_upload(&self, url: &str, fld_id: Option<&str>, new_title: Option<&str>) -> Result<serde_json::Value, ReqwestError> {
        let mut params = HashMap::new();
        params.insert("url", url.to_string());
        if let Some(id) = fld_id {
            params.insert("fld_id", id.to_string());
        }
        if let Some(title) = new_title {
            params.insert("new_title", title.to_string());
        }
        self._make_request::<serde_json::Value>(reqwest::Method::GET, "upload/url", Some(params)).await.map(|r| serde_json::to_value(r).unwrap())
    }

    pub async fn remote_upload_list(&self) -> Result<serde_json::Value, ReqwestError> {
        self._make_request::<serde_json::Value>(reqwest::Method::GET, "urlupload/list", None).await.map(|r| serde_json::to_value(r).unwrap())
    }

    pub async fn remote_upload_status(&self, file_code: &str) -> Result<serde_json::Value, ReqwestError> {
        let mut params = HashMap::new();
        params.insert("file_code", file_code.to_string());
        self._make_request::<serde_json::Value>(reqwest::Method::GET, "urlupload/status", Some(params)).await.map(|r| serde_json::to_value(r).unwrap())
    }

    pub async fn remote_upload_slots(&self) -> Result<serde_json::Value, ReqwestError> {
        self._make_request::<serde_json::Value>(reqwest::Method::GET, "urlupload/slots", None).await.map(|r| serde_json::to_value(r).unwrap())
    }

    pub async fn remote_upload_actions(&self, action: &str, file_code: Option<&str>) -> Result<serde_json::Value, ReqwestError> {
        let mut params = HashMap::new();
        params.insert(action, "1".to_string());
        if let Some(code) = file_code {
            if action == "delete_code" {
                params.insert("file_code", code.to_string());
            }
        }
        self._make_request::<serde_json::Value>(reqwest::Method::GET, "urlupload/actions", Some(params)).await.map(|r| serde_json::to_value(r).unwrap())
    }

    pub async fn create_folder(&self, name: &str, parent_id: Option<&str>) -> Result<serde_json::Value, ReqwestError> {
        let mut params = HashMap::new();
        params.insert("name", name.to_string());
        if let Some(id) = parent_id {
            params.insert("parent_id", id.to_string());
        }
        self._make_request::<serde_json::Value>(reqwest::Method::GET, "folder/create", Some(params)).await.map(|r| serde_json::to_value(r).unwrap())
    }

    pub async fn rename_folder(&self, fld_id: &str, name: &str) -> Result<serde_json::Value, ReqwestError> {
        let mut params = HashMap::new();
        params.insert("fld_id", fld_id.to_string());
        params.insert("name", name.to_string());
        self._make_request::<serde_json::Value>(reqwest::Method::GET, "folder/rename", Some(params)).await.map(|r| serde_json::to_value(r).unwrap())
    }

    pub async fn list_contents(&self, fld_id: Option<&str>) -> Result<serde_json::Value, ReqwestError> {
        let mut params = HashMap::new();
        params.insert("fld_id", fld_id.unwrap_or("0").to_string());
        self._make_request::<serde_json::Value>(reqwest::Method::GET, "folder/list", Some(params)).await.map(|r| serde_json::to_value(r).unwrap())
    }

    pub async fn list_files(&self, page: Option<i32>, per_page: Option<i32>, fld_id: Option<&str>, created: Option<&str>) -> Result<serde_json::Value, ReqwestError> {
        let mut params = HashMap::new();
        if let Some(p) = page {
            params.insert("page", p.to_string());
        }
        if let Some(pp) = per_page {
            params.insert("per_page", pp.to_string());
        }
        if let Some(id) = fld_id {
            params.insert("fld_id", id.to_string());
        }
        if let Some(c) = created {
            params.insert("created", c.to_string());
        }
        self._make_request::<serde_json::Value>(reqwest::Method::GET, "file/list", Some(params)).await.map(|r| serde_json::to_value(r).unwrap())
    }

    pub async fn file_status(&self, file_code: &str) -> Result<serde_json::Value, ReqwestError> {
        let mut params = HashMap::new();
        params.insert("file_code", file_code.to_string());
        self._make_request::<serde_json::Value>(reqwest::Method::GET, "file/check", Some(params)).await.map(|r| serde_json::to_value(r).unwrap())
    }

    pub async fn file_info(&self, file_code: &str) -> Result<serde_json::Value, ReqwestError> {
        let mut params = HashMap::new();
        params.insert("file_code", file_code.to_string());
        self._make_request::<serde_json::Value>(reqwest::Method::GET, "file/info", Some(params)).await.map(|r| serde_json::to_value(r).unwrap())
    }

    pub async fn file_image(&self, file_code: &str) -> Result<serde_json::Value, ReqwestError> {
        let mut params = HashMap::new();
        params.insert("file_code", file_code.to_string());
        self._make_request::<serde_json::Value>(reqwest::Method::GET, "file/image", Some(params)).await.map(|r| serde_json::to_value(r).unwrap())
    }

    pub async fn rename_file(&self, file_code: &str, title: &str) -> Result<serde_json::Value, ReqwestError> {
        let mut params = HashMap::new();
        params.insert("file_code", file_code.to_string());
        params.insert("title", title.to_string());
        self._make_request::<serde_json::Value>(reqwest::Method::GET, "file/rename", Some(params)).await.map(|r| serde_json::to_value(r).unwrap())
    }

    pub async fn move_file(&self, file_code: &str, fld_id: &str) -> Result<serde_json::Value, ReqwestError> {
        let mut params = HashMap::new();
        params.insert("file_code", file_code.to_string());
        params.insert("fld_id", fld_id.to_string());
        self._make_request::<serde_json::Value>(reqwest::Method::GET, "file/move", Some(params)).await.map(|r| serde_json::to_value(r).unwrap())
    }

    pub async fn search_files(&self, search_term: &str) -> Result<serde_json::Value, ReqwestError> {
        let mut params = HashMap::new();
        params.insert("search_term", search_term.to_string());
        self._make_request::<serde_json::Value>(reqwest::Method::GET, "search/videos", Some(params)).await.map(|r| serde_json::to_value(r).unwrap())
    }

}
