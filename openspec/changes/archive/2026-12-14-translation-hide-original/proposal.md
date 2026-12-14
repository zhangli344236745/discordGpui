# Proposal

## Why

消息翻译后同时展示原文与译文，长消息占用空间；专注阅读译文时需要手动忽略原文。

## What Changes

- 新增偏好「翻译时隐藏原文」。
- 开启后已翻译消息只显示译文；未翻译消息仍显示原文。
- 关闭恢复原文 + 译文。
- 偏好写入本地文件与导出。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：翻译时隐藏原文。

## Impact

- **客户端**：`app.rs`、`data/persist.rs`、`ui/settings/pages.rs`、`ui/chat/messages.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
