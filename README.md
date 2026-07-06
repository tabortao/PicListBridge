# PicListBridge

一个用于连接 Marktext / horseMD 等 Markdown 编辑器与 PicList 图床工具的 CLI 桥接程序，使用 Rust 编写，支持将本地图片通过 PicList 上传到云端图床。

## 简介

**PicListBridge** 是一个独立的命令行工具，可作为 Markdown 编辑器的图片上传器（CLI Uploader）使用。它接收本地图片路径作为参数，调用 PicList 的 HTTP API 完成上传，并将返回的图片 URL 输出到标准输出，兼容遵循标准 CLI 上传接口规范的编辑器（如 Marktext、horseMD）。

### 主要特性

- ✅ **单文件可执行程序** - 使用 Rust 构建，体积小，无运行时依赖
- ✅ **跨平台支持** - 支持 Windows、macOS、Linux
- ✅ **配置文件支持** - 支持 TOML 配置文件和环境变量
- ✅ **日志记录** - 内置结构化日志，便于调试
- ✅ **零配置使用** - 开箱即用，仅需 PicList 运行即可
- ✅ **轻量快速** - 体积小，启动快，响应迅速

### 相比 .NET 10 AOT 版本的优势

| 特性 | .NET 10 AOT | Rust 版本 | 优势说明 |
|------|-------------|-----------|----------|
| **编译工具链** | 需要 .NET SDK + C++ 工具链 | 只需 Rust 工具链 | Rust 工具链更轻量，安装简单 |
| **依赖库** | 需 C++ 运行时 (v143) | 纯 Rust，无外部依赖 | 更纯净的构建环境 |
| **构建速度** | AOT 编译较慢 | 编译速度更快 | 开发迭代效率更高 |
| **跨平台编译** | 需要各平台 .NET SDK | 使用交叉编译 | 配置简单，产物一致 |
| **内存占用** | 运行时启动占用更多内存 | 极低内存占用 | 更适合 CLI 工具场景 |
| **二进制体积** | 3-5 MB | 2-3 MB | 体积更小，便于分发 |
| **生态纯度** | 依赖 Windows 生态 | 纯 Rust 生态 | 更符合开源精神 |
| **启动速度** | 较快 | 极快 | Rust 零成本抽象，启动更快 |

## 系统要求

| 组件        | 要求                      |
| ----------- | ------------------------- |
| **操作系统** | Windows 10/11 x64, macOS, Linux |
| **PicList** | 已安装并运行，HTTP 服务已启用 |

## 使用方法

### 1. 准备工作

确保 PicList 已正确安装并运行：

1. 打开 PicList 设置
2. 进入「高级设置」→「设置 HTTP 服务」
3. 启用 HTTP 服务（默认端口 `36677`）
4. 配置好图床（如阿里云 OSS、腾讯云 COS、S3 等）

### 2. Marktext 配置

在 Marktext 中配置 CLI 上传器：

1. 打开 Marktext → 文件 → 偏好设置 → 图像
2. 选择「上传图片」选项
3. 上传服务选择 **Custom Command**
4. 命令输入框填入 PicListBridge 的完整路径：

```
C:\Path\To\PicListBridge.exe
```

> ⚠️ **注意**：Marktext 只接受单一路径，不支持带参数的命令。

### 3. horseMD 配置

[horseMD](https://github.com/BND-1/horseMD) 同样支持通过外部命令上传图片到图床，可将 PicListBridge 作为其图床上传命令使用。

1. 打开 horseMD，进入「设置」页面
2. 找到「图床上传命令」配置项
3. 在命令输入框中填入 `PicListBridge.exe` 的完整路径，例如：

```
C:\Path\To\PicListBridge.exe
```

4. 保存设置后，在 horseMD 中粘贴或上传图片时，程序会自动调用 PicListBridge，将图片通过 PicList 上传到已配置的图床，并返回图片的公网 URL

> 💡 **提示**：该用法与 Marktext 类似，horseMD 同样只接受单一可执行文件路径，不支持带参数的命令。如需自定义配置（端口、API Key 等），请直接修改 PicListBridge 的配置文件（参见下文「配置」章节）。

### 4. 使用方式

配置完成后，在 Marktext / horseMD 中：

- 直接粘贴图片 → 自动调用 PicListBridge 上传
- 拖拽图片到编辑器 → 自动上传并替换为图床 URL
- 使用快捷键 `Ctrl+Shift+U` 上传当前图片

### 5. 命令行直接调用

```powershell
# 基本用法
piclist-bridge.exe "C:\path\to\image.png"

# 指定配置文件
piclist-bridge.exe -c "C:\path\to\config.toml" "image.png"

# 启用详细日志
piclist-bridge.exe -v "image.png"

# 静默模式（无日志输出）
piclist-bridge.exe --silent "image.png"

# 查看版本
piclist-bridge.exe --version

# 查看帮助
piclist-bridge.exe --help
```

**输出**：

- 成功：输出图片 URL（如 `https://example.com/images/photo.jpg`）
- 失败：输出错误信息到 stderr，返回非零退出码

## 配置

### 配置文件位置

| 平台    | 路径                                           |
| ------- | ---------------------------------------------- |
| Windows | `%APPDATA%\piclist-bridge\config.toml`         |
| macOS   | `~/Library/Application Support/piclist-bridge/config.toml` |
| Linux   | `~/.config/piclist-bridge/config.toml`          |

### 配置文件示例

```toml
# PicList HTTP 服务地址
api_host = "127.0.0.1"

# PicList HTTP 服务端口
api_port = 36677

# 接口认证密钥（可选）
# api_key = "your-api-key"

# 上传超时时间（秒）
timeout_secs = 120

# 日志级别
log_level = "info"
```

### 环境变量

配置优先级：**命令行参数 > 环境变量 > 配置文件 > 默认值**

| 环境变量             | 说明                   | 默认值      |
| -------------------- | ---------------------- | ----------- |
| `PICLIST_API_HOST`   | PicList HTTP 服务地址  | `127.0.0.1` |
| `PICLIST_API_PORT`   | PicList HTTP 服务端口  | `36677`     |
| `PICLIST_API_KEY`    | 接口认证密钥           | 无          |
| `PICLIST_TIMEOUT`    | 上传超时时间（秒）     | `120`       |
| `PICLIST_LOG_LEVEL`  | 日志级别               | `info`      |

### 设置环境变量

**临时设置（当前终端有效）**：

```powershell
$env:PICLIST_API_PORT = "36678"
piclist-bridge.exe "image.png"
```

**永久设置（用户级别）**：

```powershell
[Environment]::SetEnvironmentVariable("PICLIST_API_PORT", "36678", "User")
```

## 编译指南

### 环境准备

- **Rust 工具链**（1.70 或更高版本）
- **Cargo**（Rust 包管理器）

### 安装 Rust

```powershell
# Windows (使用 rustup)
Invoke-WebRequest -Uri https://win.rustup.rs/x86_64 -OutFile rustup-init.exe
.\rustup-init.exe -y
```

### 编译步骤

#### 1. 克隆/下载源码

```powershell
git clone https://github.com/tabortao/PicListBridge.git
cd PicListBridge
```

#### 2. 编译 Release 版本

```powershell
cargo build --release
```

编译输出：

- `target/release/piclist-bridge.exe` - Windows 可执行程序

#### 3. 优化体积（可选）

```powershell
cargo build --profile release-small
```

### 交叉编译

```powershell
# 添加目标平台
rustup target add x86_64-apple-darwin
rustup target add x86_64-unknown-linux-gnu

# 编译 macOS 版本
cargo build --release --target x86_64-apple-darwin

# 编译 Linux 版本
cargo build --release --target x86_64-unknown-linux-gnu
```

## 项目结构

```
PicListBridge/
├── Cargo.toml              # Rust 项目配置
├── Cargo.lock              # 依赖锁定文件
├── README.md               # 本文件
├── config.example.toml     # 配置文件示例
├── src/
│   ├── main.rs             # 程序入口
│   ├── config.rs           # 配置管理
│   ├── logger.rs           # 日志初始化
│   └── api/
│       ├── mod.rs
│       ├── client.rs       # HTTP 客户端
│       └── response.rs     # API 响应定义
└── target/
    └── release/
        └── piclist-bridge.exe  # 最终可执行文件
```

## 工作原理

```
Marktext / horseMD → CLI 调用 → PicListBridge → HTTP API → PicList → 图床服务
                                                        ↓
                                                  返回图片 URL
```

1. **Marktext / horseMD** 检测到图片上传需求
2. 调用配置的 CLI 命令，传入图片本地路径
3. **PicListBridge** 读取图片文件
4. 通过 HTTP POST 请求发送到 PicList 的 `/upload` 接口
5. **PicList** 将图片上传到配置的图床
6. 返回图片的公网 URL
7. **PicListBridge** 将 URL 输出到 stdout
8. **Marktext / horseMD** 将图片链接替换为图床 URL

## 故障排除

### 常见问题

#### 1. 上传超时

**现象**：`Upload timed out after 120 seconds`

**原因**：

- PicList 到图床的网络连接慢
- 图片文件过大

**解决**：

- 检查 PicList 的图床配置
- 检查网络连接
- 调整超时时间（修改配置文件中的 `timeout_secs`）

#### 2. 无法连接到 PicList

**现象**：`Failed to send upload request`

**原因**：

- PicList 未运行
- HTTP 服务未启用
- 端口不匹配

**解决**：

```powershell
# 检查 PicList HTTP 服务是否运行
Invoke-WebRequest -Uri "http://127.0.0.1:36677/heartbeat" -UseBasicParsing
```

#### 3. 上传失败

**现象**：`Upload failed: upload error`

**原因**：

- 图床配置错误
- 图床服务端问题
- 认证信息错误

**解决**：

- 查看 PicList 日志：`%APPDATA%\piclist\piclist.log`
- 检查图床配置
- 确认 API 密钥正确（如启用）

#### 4. 配置文件未生效

**现象**：配置更改后未生效

**解决**：

- 检查配置文件路径是否正确
- 检查配置文件格式是否为有效的 TOML
- 使用 `-v` 参数启用详细日志查看加载的配置

## 技术细节

### 使用的技术栈

- **Rust** - 编程语言
- **Tokio** - 异步运行时
- **Reqwest** - HTTP 客户端
- **Serde** - JSON 序列化/反序列化
- **Clap** - 命令行参数解析
- **Tracing** - 结构化日志

### 支持的图片格式

| 格式   | Content-Type   |
| ------ | -------------- |
| JPEG   | image/jpeg     |
| PNG    | image/png      |
| GIF    | image/gif      |
| WebP   | image/webp     |
| BMP    | image/bmp      |
| SVG    | image/svg+xml  |

## 许可证

MIT License

## 贡献

欢迎提交 Issue 和 Pull Request！

## 相关项目

- [Marktext](https://github.com/marktext/marktext) - 简洁优雅的 Markdown 编辑器
- [horseMD](https://github.com/BND-1/horseMD) - 适用于本项目的 Markdown 编辑器，支持自定义图床上传命令
- [PicList](https://github.com/Kuingsmile/PicList) - 高效的云存储和图床管理工具

---

**Made with ❤️ for Marktext / horseMD + PicList users**
