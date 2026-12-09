# Proposal

## Why

语言设置目前只影响登录页与设置侧栏标签；切到 English 后，聊天头部、输入框、语音房间、通话面板仍大量显示中文，商用体验不一致。

## What Changes

- 新增全局当前语言与核心界面字典 `i18n::t(中文原文)`。
- 翻译高流量界面：
  - 聊天头部：在线状态、群成员数、通话状态与加入/结束；
  - 输入框：发送、取消、停止、删除、回复、成员选择、语音上传；
  - 语音状态条与语音房间：全屏、区域、静音、摄像头、共享、诊断、音板；
  - 通话记录、群组通话浮层、通话摘要卡片。
- 动态模板按语言分支处理（人数、时长、相对时间、丢包/抖动）。
- 未收录字符串原样回退中文，便于后续分批补齐。
- 语言切换立即刷新界面，偏好持久化不变。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：核心界面英文化（第一批）。

## Impact

- **客户端**：`src/i18n.rs`、`src/app.rs`、`src/data/models.rs`、`src/ui/chat/*`、`src/ui/voice_room.rs`、`src/ui/voice_status.rs`、`src/ui/call_history_panel.rs`。
- **服务端**：无改动。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`、`scripts/voice-e2e.sh`、`pytest`、`openspec validate --all --strict`。
