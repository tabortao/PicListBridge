use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::env;
use std::path::PathBuf;

/// 应用程序配置
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    /// PicList HTTP 服务地址
    #[serde(default = "default_host")]
    pub api_host: String,

    /// PicList HTTP 服务端口
    #[serde(default = "default_port")]
    pub api_port: u16,

    /// 接口认证密钥（可选）
    pub api_key: Option<String>,

    /// 上传超时时间（秒）
    #[serde(default = "default_timeout")]
    pub timeout_secs: u64,

    /// 日志级别
    #[serde(default = "default_log_level")]
    pub log_level: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            api_host: default_host(),
            api_port: default_port(),
            api_key: None,
            timeout_secs: default_timeout(),
            log_level: default_log_level(),
        }
    }
}

fn default_host() -> String {
    "127.0.0.1".to_string()
}

fn default_port() -> u16 {
    36677
}

fn default_timeout() -> u64 {
    120
}

fn default_log_level() -> String {
    "info".to_string()
}

impl Config {
    /// 从多个来源加载配置（环境变量覆盖配置文件）
    pub fn load(config_path: Option<PathBuf>) -> Result<Self> {
        let mut config = Config::default();

        // 1. 尝试从配置文件加载
        if let Some(path) = config_path {
            if path.exists() {
                config = Config::from_file(&path)?;
            }
        } else if let Some(default_path) = Self::default_config_path() {
            if default_path.exists() {
                config = Config::from_file(&default_path)?;
            }
        }

        // 2. 环境变量覆盖配置文件
        config.apply_env_overrides();

        Ok(config)
    }

    /// 从文件加载配置
    fn from_file(path: &PathBuf) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file: {}", path.display()))?;

        let config: Config = toml::from_str(&content)
            .with_context(|| format!("Failed to parse config file: {}", path.display()))?;

        Ok(config)
    }

    /// 应用环境变量覆盖
    fn apply_env_overrides(&mut self) {
        if let Ok(host) = env::var("PICLIST_API_HOST") {
            self.api_host = host;
        }

        if let Ok(port_str) = env::var("PICLIST_API_PORT") {
            if let Ok(port) = port_str.parse::<u16>() {
                self.api_port = port;
            }
        }

        if let Ok(key) = env::var("PICLIST_API_KEY") {
            self.api_key = Some(key);
        }

        if let Ok(timeout_str) = env::var("PICLIST_TIMEOUT") {
            if let Ok(timeout) = timeout_str.parse::<u64>() {
                self.timeout_secs = timeout;
            }
        }

        if let Ok(log_level) = env::var("PICLIST_LOG_LEVEL") {
            self.log_level = log_level;
        }
    }

    /// 获取默认配置文件路径
    pub fn default_config_path() -> Option<PathBuf> {
        ProjectDirs::from("", "", "piclist-bridge").map(|dirs| dirs.config_dir().join("config.toml"))
    }

    /// 确保配置目录存在
    #[allow(dead_code)]
    pub fn ensure_config_dir() -> Result<Option<PathBuf>> {
        if let Some(dirs) = ProjectDirs::from("", "", "piclist-bridge") {
            let config_dir = dirs.config_dir();
            if !config_dir.exists() {
                std::fs::create_dir_all(config_dir)
                    .with_context(|| format!("Failed to create config directory: {}", config_dir.display()))?;
            }
            Ok(Some(config_dir.join("config.toml")))
        } else {
            Ok(None)
        }
    }

    /// 构建上传 URL
    pub fn build_upload_url(&self) -> String {
        let base_url = format!("http://{}:{}/upload", self.api_host, self.api_port);

        if let Some(key) = &self.api_key {
            format!("{}?key={}", base_url, urlencoding::encode(key))
        } else {
            base_url
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.api_host, "127.0.0.1");
        assert_eq!(config.api_port, 36677);
        assert_eq!(config.timeout_secs, 120);
        assert_eq!(config.log_level, "info");
        assert!(config.api_key.is_none());
    }

    #[test]
    fn test_build_upload_url_without_key() {
        let config = Config::default();
        assert_eq!(config.build_upload_url(), "http://127.0.0.1:36677/upload");
    }

    #[test]
    fn test_build_upload_url_with_key() {
        let config = Config {
            api_key: Some("test-key".to_string()),
            ..Default::default()
        };
        assert_eq!(
            config.build_upload_url(),
            "http://127.0.0.1:36677/upload?key=test-key"
        );
    }
}
