# Proposal

## Why

附件预览可以打开原文件，但不能保存到本地；用户需要离线保留图片/文件时只能依赖浏览器另存。

## What Changes

- 预览弹层新增「保存到本地」：
  - 后台线程下载附件 URL（`ureq`）；
  - 下载完成后弹出保存对话框并写入用户选择路径；
  - 预览内显示「正在下载…」/成功路径/失败原因。
- 无 URL 的演示附件不显示保存按钮，提示没有可下载地址。
- 下载失败不清空预览，用户可重试。

**BREAKING**：无。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-media`：附件保存到本地。

## Impact

- **客户端**：`ui/chat/attachment_preview.rs`、`app.rs`。
- **验证**：`cargo test`、client-e2e。
