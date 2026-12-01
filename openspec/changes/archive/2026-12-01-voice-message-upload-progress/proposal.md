# Proposal

## Why

语音消息上传没有进度，长录音时用户不知道是否卡住，也无法取消；取消后录音还会丢失。

## What Changes

- 语音发送改用分片上传并记录 `sent/total`。
- 输入栏显示上传进度条与百分比。
- 上传中可取消；服务端分片任务会删除，客户端保留录音回到预览。
- 上传失败同样恢复预览，允许重试。
- 上传完成才删除临时文件。

**BREAKING**：无。仅客户端上传体验。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-media`：语音消息上传进度与取消。

## Impact

- **客户端**：`app.rs`、`ui/chat/composer.rs`，复用 `upload_attachment_tracked`。
- **验证**：cargo test、build-voice、client-e2e。
