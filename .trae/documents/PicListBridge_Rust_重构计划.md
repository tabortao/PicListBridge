# PicListBridge Rust 重构计划

## 项目概述

将 .NET 10 版本的 PicListBridge 重构为 Rust 实现，实现跨平台支持、单文件可执行程序输出，并添加配置文件和日志功能。

## 原项目功能分析

### 核心功能
1. CLI 工具，接收单个图片路径参数
2. 通过 HTTP POST multipart/form-data 上传图片到 PicList
3. 解析 JSON 响应，提取上传后的图片 URL
4. 支持环境变量配置 API 地址、端口和密钥
5. 超时时间 120 秒

### 支持的图片格式
- JPEG (image/jpeg)
- PNG (image/png)
- GIF (image/gif)
- WebP (image/webp)
- BMP (image/bmp)
- SVG (image/svg+xml)

### 环境变量
- `PICLIST_API_HOST`: 默认 127.0.0.1
- `PICLIST_API_PORT`: 默认 36677
- `PICLIST_API_KEY`: 可选认证密钥

---

## 技术方案

### 1. Crate 选择

| 功能 | Crate | 版本 |
|-----|-------|------|
| HTTP 客户端 | reqwest | 0.12 |
| JSON 处理 | serde + serde_json | 1.0 |
| 命令行解析 | clap | 4.5 |
| 配置管理 | config + directories | 0.14 + 5.0 |
| 日志 | tracing + tracing-subscriber | 0.1 + 0.3 |
| 错误处理 | anyhow | 1.0 |
| 异步运行时 | tokio | 1.37 |
| URL 编码 | urlencoding | 2.1 |

### 2. 项目结构

```
PicListBridge/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── config.example.toml
├── src/
│   ├── main.rs           # 程序入口
│   ├── config.rs         # 配置管理
│   ├── uploader.rs       # 上传核心逻辑
│   ├── api/
│   │   ├── mod.rs
│   │   ├── client.rs     # HTTP 客户端
│   │   └── response.rs   # API 响应定义
│   └── logger.rs         # 日志初始化
└── .cargo/
    └── config.toml       # 交叉编译配置
```

### 3. 配置优先级（从高到低）

1. 命令行参数
2. 环境变量
3. 配置文件
4. 默认值

### 4. 配置文件位置

| 平台 | 路径 |
|-----|------|
| Windows | `%APPDATA%\piclist-bridge\config.toml` |
| macOS | `~/Library/Application Support/piclist-bridge/config.toml` |
| Linux | `~/.config/piclist-bridge/config.toml` |

---

## 实施步骤

### Phase 1: 项目初始化

1. 创建 Rust 项目结构
2. 配置 Cargo.toml 依赖
3. 创建基础目录结构

### Phase 2: 核心功能实现

1. **配置模块** (`src/config.rs`)
   - 定义配置结构体
   - 实现配置加载（文件 + 环境变量）
   - 实现默认值

2. **API 响应模块** (`src/api/response.rs`)
   - 定义 UploadResponse 结构体
   - 实现 URL 提取逻辑

3. **上传模块** (`src/uploader.rs`)
   - 实现图片格式检测
   - 实现 multipart 表单构建
   - 实现 HTTP 上传逻辑
   - 实现超时控制

4. **日志模块** (`src/logger.rs`)
   - 初始化 tracing-subscriber
   - 支持日志级别配置

5. **主程序** (`src/main.rs`)
   - CLI 参数解析
   - 主流程协调
   - 错误处理

### Phase 3: 构建优化

1. 配置 release 构建优化
2. 添加交叉编译配置
3. 测试单文件可执行程序输出

### Phase 4: 文档和示例

1. 编写 README.md
2. 创建配置文件示例
3. 编写使用说明

---

## 关键实现细节

### 配置结构

```rust
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    #[serde(default = "default_host")]
    pub api_host: String,
    #[serde(default = "default_port")]
    pub api_port: u16,
    pub api_key: Option<String>,
    #[serde(default = "default_timeout")]
    pub timeout_secs: u64,
    #[serde(default = "default_log_level")]
    pub log_level: String,
}
```

### 上传函数签名

```rust
pub async fn upload_image(
    client: &reqwest::Client,
    config: &Config,
    image_path: &Path,
) -> anyhow::Result<String>
```

### CLI 参数

```rust
#[derive(Parser)]
#[command(name = "piclist-bridge")]
#[command(about = "CLI tool for uploading images to PicList")]
struct Cli {
    /// Path to the image file
    image_path: PathBuf,
    
    /// Configuration file path
    #[arg(short, long)]
    config: Option<PathBuf>,
    
    /// Enable verbose logging
    #[arg(short, long)]
    verbose: bool,
}
```

---

## 构建配置

### Cargo.toml 关键配置

```toml
[profile.release]
opt-level = 3
lto = true
codegen-units = 1
strip = true
panic = "abort"
```

### 交叉编译目标

- `x86_64-pc-windows-msvc`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-unknown-linux-gnu`

---

## 验证清单

- [ ] 项目能成功编译
- [ ] 单文件可执行程序生成
- [ ] 支持所有原项目图片格式
- [ ] 环境变量配置正常工作
- [ ] 配置文件加载正常工作
- [ ] 日志输出正常工作
- [ ] 超时控制正常工作
- [ ] 错误处理完善
- [ ] 跨平台编译成功
