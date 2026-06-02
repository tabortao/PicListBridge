use serde::Deserialize;

/// PicList 上传 API 响应
#[derive(Debug, Clone, Deserialize)]
pub struct UploadResponse {
    /// 是否成功
    pub success: bool,

    /// 消息（成功或错误信息）
    pub message: Option<String>,

    /// 上传结果（图片 URL 列表）
    pub result: Option<Vec<String>>,
}

impl UploadResponse {
    /// 从响应中提取第一个图片 URL
    pub fn get_first_url(&self) -> anyhow::Result<String> {
        if !self.success {
            let msg = self.message.as_deref().unwrap_or("Unknown error");
            anyhow::bail!("Upload failed: {}", msg);
        }

        self.result
            .as_ref()
            .and_then(|r| r.first().cloned())
            .ok_or_else(|| anyhow::anyhow!("Upload succeeded but no URL in response"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_success_response_with_url() {
        let response = UploadResponse {
            success: true,
            message: None,
            result: Some(vec!["https://example.com/image.png".to_string()]),
        };
        assert_eq!(
            response.get_first_url().unwrap(),
            "https://example.com/image.png"
        );
    }

    #[test]
    fn test_failed_response() {
        let response = UploadResponse {
            success: false,
            message: Some("Invalid API key".to_string()),
            result: None,
        };
        let err = response.get_first_url().unwrap_err();
        assert!(err.to_string().contains("Upload failed: Invalid API key"));
    }

    #[test]
    fn test_success_without_url() {
        let response = UploadResponse {
            success: true,
            message: None,
            result: None,
        };
        let err = response.get_first_url().unwrap_err();
        assert!(err
            .to_string()
            .contains("Upload succeeded but no URL in response"));
    }

    #[test]
    fn test_success_with_empty_result() {
        let response = UploadResponse {
            success: true,
            message: None,
            result: Some(vec![]),
        };
        let err = response.get_first_url().unwrap_err();
        assert!(err
            .to_string()
            .contains("Upload succeeded but no URL in response"));
    }
}
