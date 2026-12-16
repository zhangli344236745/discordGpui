# Proposal

## Why

开启「翻译时隐藏原文」后，用户想核对某条消息原文只能切换全局开关再切回，操作繁琐。

## What Changes

- 开启隐藏原文时，每条译文标题右侧显示「查看原文 / 收起原文」。
- 按消息键（优先后端 ID，本地消息用作者+时间+正文）临时展开该条原文。
- 全局关闭隐藏原文时不显示该按钮，原文与译文同时展示。
- 临时展开状态仅保存在本次运行内存，不写入快照。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：译文逐条展开原文。

## Impact

- **客户端**：`app.rs`、`ui/chat/messages.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
