# Proposal

## Why

目前只有 macOS 打包与自动安装；Windows/Linux 用户没有正式产物，客户端更新检查也硬编码 macOS。

## What Changes

- 新增 Linux 发布脚本：二进制、`.desktop`、SVG 图标、tar.gz 与 `linux-<arch>` 清单。
- 新增 Windows PowerShell 发布脚本：exe、zip 与 `windows-<arch>` 清单。
- 客户端按运行平台请求 `releases/latest`；macOS 自动安装，Linux/Windows 打开下载页。
- 发布清单示例补充 linux/windows 平台。
- 文档补充跨平台打包与 voice-livekit 构建说明。

**BREAKING**：无。新增脚本与平台映射。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-deployment`：Windows/Linux 发布与平台感知更新。

## Impact

- **发布**：`scripts/release-linux.sh`、`scripts/release-windows.ps1`、`assets/discord-gpui.svg`。
- **客户端**：`update.rs` 平台/架构映射、设置页按钮分支。
- **验证**：cargo test、build-voice、client-e2e、shell 语法。
