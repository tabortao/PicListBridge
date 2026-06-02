use anyhow::Result;
use tracing_subscriber::EnvFilter;

/// 初始化日志系统
pub fn init(log_level: &str) -> Result<()> {
    // 构建过滤器
    let filter = EnvFilter::try_new(format!("piclist_bridge={}", log_level))
        .or_else(|_| EnvFilter::try_new(log_level))
        .unwrap_or_else(|_| EnvFilter::new("info"));

    // 初始化 subscriber
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .with_thread_ids(false)
        .with_file(false)
        .with_line_number(false)
        .init();

    Ok(())
}

/// 初始化静默模式（无日志输出）
pub fn init_silent() -> Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::ERROR)
        .with_target(false)
        .with_thread_ids(false)
        .with_file(false)
        .with_line_number(false)
        .init();

    Ok(())
}
