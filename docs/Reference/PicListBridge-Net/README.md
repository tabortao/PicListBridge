# PicListBridge

一个用于连接 Marktext 编辑器与 PicList 图床工具的 CLI 桥接程序，支持将本地图片通过 PicList 上传到云端图床。

## 简介

**PicListBridge** 是一个独立的命令行工具，作为 Marktext 的图片上传器（CLI Uploader）使用。它接收本地图片路径作为参数，调用 PicList 的 HTTP API 完成上传，并将返回的图片 URL 输出到标准输出，完美兼容 Marktext 的 CLI 上传接口规范。

### 主要特性

- ✅ **原生 AOT 编译** - 单文件可执行，无需 .NET 运行时
- ✅ **零配置使用** - 开箱即用，仅需 PicList 运行即可
- ✅ **环境变量支持** - 支持自定义 API 地址、端口和认证密钥
- ✅ **轻量快速** - 体积小，启动快，响应迅速
- ✅ **跨平台** - 基于 .NET 10，支持 Windows x64

## 系统要求

| 组件           | 要求                |
| ------------ | ----------------- |
| **操作系统**     | Windows 10/11 x64 |
| **PicList**  | 已安装并运行，HTTP 服务已启用 |
| **.NET 运行时** | 不需要（AOT 编译版本）     |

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
4. 命令输入框填入 PicListBridge.exe 的完整路径：

```
C:\Path\To\PicListBridge.exe
```

> ⚠️ **注意**：Marktext 只接受单一路径，不支持带参数的命令。

### 3. 使用方式

配置完成后，在 Marktext 中：

- 直接粘贴图片 → 自动调用 PicListBridge 上传
- 拖拽图片到编辑器 → 自动上传并替换为图床 URL
- 使用快捷键 `Ctrl+Shift+U` 上传当前图片

### 4. 命令行直接调用

```powershell
# 基本用法
PicListBridge.exe "C:\path\to\image.png"

# 示例
PicListBridge.exe "D:\Documents\photo.jpg"
```

**输出**：

- 成功：输出图片 URL（如 `https://example.com/images/photo.jpg`）
- 失败：输出错误信息到 stderr，返回非零退出码

## 环境变量配置（可选）

| 环境变量               | 说明                | 默认值         |
| ------------------ | ----------------- | ----------- |
| `PICLIST_API_HOST` | PicList HTTP 服务地址 | `127.0.0.1` |
| `PICLIST_API_PORT` | PicList HTTP 服务端口 | `36677`     |
| `PICLIST_API_KEY`  | 接口认证密钥（如已启用）      | 无           |

### 设置环境变量

**临时设置（当前终端有效）**：

```powershell
$env:PICLIST_API_PORT = "36678"
PicListBridge.exe "image.png"
```

**永久设置（用户级别）**：

```powershell
[Environment]::SetEnvironmentVariable("PICLIST_API_PORT", "36678", "User")
```

**Windows 设置界面**：

1. 右键「此电脑」→ 属性 → 高级系统设置
2. 环境变量 → 用户变量 → 新建
3. 变量名：`PICLIST_API_PORT`，变量值：`36678`

## 编译指南

### 环境准备

- **.NET 10 SDK** 或更高版本
- **Visual Studio 2022** 或 **Visual Studio Build Tools**
- **C++ 工作负载**（AOT 编译必需）：
  - 桌面开发用 C++
  - MSVC v143 - VS 2022 C++ x64/x86 生成工具

### 安装 C++ 工具链

通过 Visual Studio Installer 安装：

```
工作负载 → 使用 C++ 的桌面开发 ✓
单个组件 → MSVC v143 - VS 2022 C++ x64/x86 生成工具 ✓
```

### 编译步骤

#### 1. 克隆/下载源码

```powershell
git clone https://github.com/tabortao/PicListBridge.git
cd PicListBridge
```

#### 2. AOT 编译（推荐）

```powershell
dotnet publish -c Release -r win-x64 -o .\publish-aot
```

编译输出：

- `PicListBridge.exe` - 单文件可执行程序（约 3-5MB）
- 无需 .NET 运行时即可运行

#### 3. 框架依赖编译（体积更小，需安装 .NET 10）

修改 `PicListBridge.csproj`：

```xml
<PublishAot>false</PublishAot>
<SelfContained>false</SelfContained>
```

然后编译：

```powershell
dotnet publish -c Release -r win-x64 --self-contained false -o .\publish
```

### 编译配置说明

**PicListBridge.csproj** 关键配置项：

```xml
<PropertyGroup>
    <!-- 目标框架 -->
    <TargetFramework>net10.0</TargetFramework>

    <!-- AOT 编译 -->
    <PublishAot>true</PublishAot>

    <!-- 单文件发布 -->
    <PublishSingleFile>true</PublishSingleFile>

    <!-- 自包含（打包运行时） -->
    <SelfContained>true</SelfContained>

    <!-- 目标平台 -->
    <RuntimeIdentifier>win-x64</RuntimeIdentifier>

    <!-- 不变全球化（减小体积） -->
    <InvariantGlobalization>true</InvariantGlobalization>
</PropertyGroup>
```

## 项目结构

```
PicListBridge/
├── PicListBridge.cs          # 主程序源码
├── PicListBridge.csproj      # 项目配置文件
├── README.md                 # 本文件
├── publish-aot/              # AOT 编译输出目录
│   └── PicListBridge.exe     # 最终可执行文件
└── docs/                     # 文档目录
    └── Reference/
        └── uploader.ts       # Marktext 上传器参考实现
```

## 工作原理

```
Marktext → CLI 调用 → PicListBridge → HTTP API → PicList → 图床服务
                                              ↓
                                        返回图片 URL
```

1. **Marktext** 检测到图片上传需求
2. 调用配置的 CLI 命令，传入图片本地路径
3. **PicListBridge** 读取图片文件
4. 通过 HTTP POST 请求发送到 PicList 的 `/upload` 接口
5. **PicList** 将图片上传到配置的图床
6. 返回图片的公网 URL
7. **PicListBridge** 将 URL 输出到 stdout
8. **Marktext** 将图片链接替换为图床 URL

## 故障排除

### 常见问题

#### 1. 上传超时

**现象**：`Upload timed out (60 seconds)`

**原因**：

- PicList 到图床的网络连接慢
- 图片文件过大

**解决**：

- 检查 PicList 的图床配置
- 检查网络连接
- 调整超时时间（修改源码中的 `client.Timeout`）

#### 2. 无法连接到 PicList

**现象**：`Cannot connect to PicList server`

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

#### 4. AOT 编译失败

**现象**：`Platform linker not found`

**原因**：未安装 C++ 工具链

**解决**：安装 Visual Studio 的「使用 C++ 的桌面开发」工作负载

## 技术细节

### 使用的技术栈

- **.NET 10** - 目标框架
- **Native AOT** - 原生编译，无运行时依赖
- **HttpClient** - HTTP 通信
- **System.Text.Json** - JSON 解析

### 支持的图片格式

| 格式   | Content-Type  |
| ---- | ------------- |
| JPEG | image/jpeg    |
| PNG  | image/png     |
| GIF  | image/gif     |
| WebP | image/webp    |
| BMP  | image/bmp     |
| SVG  | image/svg+xml |

## 许可证

MIT License

## 贡献

欢迎提交 Issue 和 Pull Request！

## 相关项目

- [Marktext](https://github.com/marktext/marktext) - 简洁优雅的 Markdown 编辑器
- [PicList](https://github.com/Kuingsmile/PicList) - 高效的云存储和图床管理工具

---

**Made with ❤️ for Marktext + PicList users**
