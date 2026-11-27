# Proposal

## Why

附件卡片已加载真实缩略图，但点击后的预览弹层仍是「占位图 + 复制文件名（演示下载）」：
图片看不到原图，文件不能打开或复制链接，是附件链路最后一个明显占位。

## What Changes

- 预览弹层读取 `Attachment.url`：
  - 图片用 `ensure_image` 加载原图并等比展示（最大 320px 高）；
  - 加载中显示提示，失败/无 URL 显示图标与说明；
  - 文件显示图标 + 「可在浏览器打开」。
- 底部操作：
  - `复制链接`（无 URL 时复制文件名）；
  - `打开原文件`（http/https 才调用系统浏览器，随后关闭弹层）。
- 移除「演示数据 / 演示下载」文案。

**BREAKING**：无。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-media`：附件预览与打开/复制链接。

## Impact

- **客户端**：`ui/chat/attachment_preview.rs`、`app.rs`、`ui/chat/messages.rs`。
- **验证**：`cargo test`、client-e2e。
