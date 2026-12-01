# Design

## Context

macOS 已有 `.app`/DMG/ZIP 与公证脚本；更新清单接口按 platform/arch 查询；客户端此前固定请求 macos。

## Goals / Non-Goals

**Goals：** 提供 Linux/Windows 可重复打包脚本；客户端按平台更新；不破坏 macOS。

**Non-Goals：** 在 CI 中实际产出并签名 Windows/Linux 包、MSI/DEB/RPM、自动安装（Windows/Linux 仍打开下载页）。

## Decisions

- **Linux**：tar.gz 包含 `bin/discord-gpui`、`.desktop`、`share/icons`、README；`VOICE=1` 可选 voice-livekit。
- **Windows**：PowerShell 生成 zip 与 `releases.json`；`-Voice 1` 可选 voice-livekit。
- **平台映射**：`release_platform()` 返回 macos/windows/linux；`release_arch()` 仅 macOS 将 aarch64 映射 arm64。
- **客户端**：macOS 显示「下载并安装」，其他平台「打开下载页」。
- **清单**：平台键与脚本输出的 uname/PROCESSOR_ARCHITECTURE 一致。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 未在 Windows/Linux 实机验证 | 脚本与文档就绪，需目标平台执行后再标记分发 |
| Linux 系统依赖 | README/运维文档注明 GPUI 所需系统库 |
| Windows 架构差异 | ARM64 映射 aarch64 |
| 语音跨平台 | 默认 VOICE=0，验证后可开启 |
