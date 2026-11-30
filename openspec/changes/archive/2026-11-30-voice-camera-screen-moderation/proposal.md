# Proposal

## Why

管理员目前只能静音或移出语音参与者，无法关闭他人的摄像头或屏幕共享；服务端虽接受 `camera_off` / `screen_off` 回退动作，但事件未标明治理来源，客户端也无法区分普通状态同步。

## What Changes

- `VOICE_STATE_UPDATE` 增加 `moderated: {user_id, action}`，只在治理操作时携带。
- 支持 `camera_off`、`screen_off` 动作写入投影并广播。
- 被治理客户端收到事件后关闭摄像头或停止共享，并驱动本地引擎。
- 管理员在参与者列表点击摄像头/共享图标即可关闭对应媒体。
- 事件中的 `remove` 若指向自己，客户端直接离开语音房间。

**BREAKING**：无。事件字段 additive。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：频道语音摄像头/共享治理与本端同步。

## Impact

- **后端**：`api/v1/voice.py`。
- **客户端**：`app.rs`、`ui/voice_room.rs`。
- **验证**：pytest、ruff、cargo test、client-e2e。
