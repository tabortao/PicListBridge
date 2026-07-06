# 变更日志 (ChangeLog)

本项目的所有重要变更都会记录在此文件中。

本文件格式遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.0.0/) 规范，
本项目遵循 [语义化版本](https://semver.org/lang/zh-CN/) 规范。

## [未发布]

### 新增 (Added)

- 新增对 [horseMD](https://github.com/BND-1/horseMD) 编辑器的支持
  - 在 README.md「使用方法」章节新增「horseMD 配置」小节
  - 说明如何在 horseMD 的「设置 → 图床上传命令」中填入 `D:\PicListBridge\PicListBridge.exe` 完成图片上传
  - 在「工作原理」章节中同步更新流程图，加入 horseMD 调用方
  - 在「相关项目」章节中新增 horseMD 项目链接
  - 调整文档尾部声明为 "Made with ❤️ for Marktext / horseMD + PicList users"

## [0.1.0] - 2025-XX-XX

### 新增 (Added)

- 首次发布 Rust 重构版本
- 支持作为 Marktext 的 Custom Command CLI 图片上传器
- 支持通过配置文件与环境变量配置 PicList HTTP 服务地址、端口、API Key、超时等
- 内置结构化日志（tracing）
- 支持 JPEG / PNG / GIF / WebP / BMP / SVG 等常见图片格式
- 提供 `cargo build --release` 编译脚本与交叉编译指南
