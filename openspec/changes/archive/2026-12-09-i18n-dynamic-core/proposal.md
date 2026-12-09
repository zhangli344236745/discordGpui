# Proposal

## Why

静态文案已覆盖，但聊天中的动态长句（新消息、转发、回复、翻译、语音播放列表、搜索结果、频道欢迎）仍显示中文；且后续新增直接文案容易遗漏翻译。

## What Changes

- 翻译核心聊天动态模板：
  - 新消息跳转、转发来源、回复引用；
  - 译文标题、语音播放列表与语音管理计数；
  - 全站搜索结果、频道欢迎语；
  - 语音消息时长标签。
- 新增 i18n 回归测试：
  - 扫描 `src/ui` 所有 `.child("中文")`；
  - 发现未包装的直接静态文案即失败。
- 未覆盖文案仍回退中文。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：核心动态文案英文化与翻译回归守卫（第七批）。

## Impact

- **客户端**：`src/i18n.rs`、`src/ui/chat/messages.rs`。
- **服务端**：无改动。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`（英文界面）、`scripts/voice-e2e.sh`、`pytest`、`openspec validate --all --strict`。
