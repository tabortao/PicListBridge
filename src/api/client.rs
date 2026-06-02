use crate::api::response::UploadResponse;
use crate::config::Config;
use anyhow::{Context, Result};
use reqwest::multipart::{Form, Part};
use reqwest::Client;
use std::path::Path;
use tokio::fs;
use tokio::time::{timeout, Duration};
use tracing::{debug, info, instrument};

/// PicList API 客户端
#[derive(Debug, Clone)]
pub struct ApiClient {
    client: Client,
}

impl ApiClient {
    /// 创建新的 API 客户端
    pub fn new() -> Result<Self> {
        let client = Client::builder()
            .build()
            .context("Failed to create HTTP client")?;

        Ok(Self { client })
    }

    /// 上传图片到 PicList
    #[instrument(skip(self, config), fields(image_path = %image_path.display()))]
    pub async fn upload_image(&self, config: &Config, image_path: &Path) -> Result<String> {
        // 检查文件是否存在
        if !image_path.exists() {
            anyhow::bail!("Image file not found: {}", image_path.display());
        }

        // 获取文件名
        let file_name = image_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("image")
            .to_string();

        // 获取 Content-Type
        let content_type = get_content_type(image_path);
        debug!("Detected content type: {} for file: {}", content_type, file_name);

        // 读取文件内容
        info!("Reading image file: {}", image_path.display());
        let image_data = fs::read(image_path)
            .await
            .with_context(|| format!("Failed to read image file: {}", image_path.display()))?;

        debug!("Image file size: {} bytes", image_data.len());

        // 构建 multipart 表单
        let part = Part::bytes(image_data)
            .file_name(file_name)
            .mime_str(content_type)
            .context("Failed to set content type")?;

        let form = Form::new().part("file", part);

        // 构建 URL
        let url = config.build_upload_url();
        info!("Uploading to: {}", url);

        // 发送请求（带超时）
        let request = self.client.post(&url).multipart(form);

        let response = timeout(
            Duration::from_secs(config.timeout_secs),
            request.send(),
        )
        .await
        .map_err(|_| anyhow::anyhow!("Upload timed out after {} seconds", config.timeout_secs))?
        .context("Failed to send upload request")?;

        // 检查响应状态
        let status = response.status();
        debug!("Response status: {}", status);

        if !status.is_success() {
            let error_text = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            anyhow::bail!("HTTP error {}: {}", status, error_text);
        }

        // 解析响应
        let response_body: UploadResponse = response
            .json()
            .await
            .context("Failed to parse upload response")?;

        debug!("Response body: {:?}", response_body);

        // 提取 URL
        let url = response_body.get_first_url()?;
        info!("Upload successful, URL: {}", url);

        Ok(url)
    }
}

impl Default for ApiClient {
    fn default() -> Self {
        Self::new().expect("Failed to create default API client")
    }
}

/// 根据文件扩展名获取 Content-Type
fn get_content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some(ext) => match ext.to_lowercase().as_str() {
            "jpg" | "jpeg" => "image/jpeg",
            "png" => "image/png",
            "gif" => "image/gif",
            "webp" => "image/webp",
            "bmp" => "image/bmp",
            "svg" => "image/svg+xml",
            _ => "application/octet-stream",
        },
        None => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_content_type() {
        assert_eq!(
            get_content_type(Path::new("test.jpg")),
            "image/jpeg"
        );
        assert_eq!(
            get_content_type(Path::new("test.JPEG")),
            "image/jpeg"
        );
        assert_eq!(
            get_content_type(Path::new("test.png")),
            "image/png"
        );
        assert_eq!(
            get_content_type(Path::new("test.gif")),
            "image/gif"
        );
        assert_eq!(
            get_content_type(Path::new("test.webp")),
            "image/webp"
        );
        assert_eq!(
            get_content_type(Path::new("test.bmp")),
            "image/bmp"
        );
        assert_eq!(
            get_content_type(Path::new("test.svg")),
            "image/svg+xml"
        );
        assert_eq!(
            get_content_type(Path::new("test.unknown")),
            "application/octet-stream"
        );
        assert_eq!(
            get_content_type(Path::new("test")),
            "application/octet-stream"
        );
    }
}
