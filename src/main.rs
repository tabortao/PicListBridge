use anyhow::{Context, Result};
use clap::Parser;
use std::env;
use std::path::PathBuf;
use tracing::{debug, info};

mod api;
mod config;
mod logger;

use api::ApiClient;
use config::Config;

/// PicListBridge - CLI tool for uploading images to PicList
#[derive(Parser, Debug)]
#[command(name = "piclist-bridge")]
#[command(about = "CLI tool for uploading images to PicList")]
#[command(version)]
struct Cli {
    /// Path to the image file
    image_path: PathBuf,

    /// Configuration file path
    #[arg(short, long)]
    config: Option<PathBuf>,

    /// Enable verbose logging
    #[arg(short, long)]
    verbose: bool,

    /// Silent mode (no log output)
    #[arg(long)]
    silent: bool,
}

#[tokio::main]
async fn main() {
    match run().await {
        Ok(url) => {
            // 输出 URL 到标准输出（这是 Marktext 期望的）
            println!("{}", url);
            std::process::exit(0);
        }
        Err(e) => {
            // 输出错误到标准错误
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}

async fn run() -> Result<String> {
    // 解析命令行参数
    let cli = Cli::parse();

    // 初始化日志
    if !cli.silent {
        let log_level = if cli.verbose { "debug" } else { "info" };
        let _ = logger::init(log_level);
    } else {
        let _ = logger::init_silent();
    }

    info!("PicListBridge starting...");
    debug!("CLI args: {:?}", cli);

    // 加载配置
    let config = Config::load(cli.config)?;
    debug!("Loaded config: {:?}", config);

    // 处理图片路径
    let image_path = process_image_path(&cli.image_path)?;
    info!("Processing image: {}", image_path.display());

    // 创建 API 客户端并上传
    let client = ApiClient::new()?;
    let url = client.upload_image(&config, &image_path).await?;

    Ok(url)
}

/// 处理图片路径（展开环境变量并转换为绝对路径）
fn process_image_path(path: &PathBuf) -> Result<PathBuf> {
    // 转换为字符串以处理环境变量
    let path_str = path.to_string_lossy();

    // 展开环境变量
    let expanded = if path_str.contains('%') || path_str.contains('$') {
        env::var_os(path_str.as_ref())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                // 尝试手动展开 Windows 风格的环境变量
                let mut result = path_str.to_string();
                for (key, value) in env::vars() {
                    let windows_pattern = format!("%{}%", key);
                    let unix_pattern = format!("${}", key);
                    result = result.replace(&windows_pattern, &value);
                    result = result.replace(&unix_pattern, &value);
                }
                PathBuf::from(result)
            })
    } else {
        path.clone()
    };

    // 转换为绝对路径
    let absolute = expanded
        .canonicalize()
        .with_context(|| format!("Failed to resolve path: {}", expanded.display()))?;

    Ok(absolute)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_process_image_path() {
        // 创建临时文件
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"test").unwrap();
        let path = temp_file.path().to_path_buf();

        // 测试路径处理
        let result = process_image_path(&path).unwrap();
        assert!(result.exists());
    }
}
