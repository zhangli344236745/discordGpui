# Proposal

## Why

群通话已可用，但发起人和群主无法管理参与者：有人误开麦或需要移出时只能让对方自行操作。视频参与者超过 4 路后宫格会挤压，缺少聚焦与分页。

## What Changes

- 群通话参与者增加 `muted` 状态；`GROUP_CALL_UPDATE` 携带该状态。
- 新增 `PATCH /group-dms/{id}/call/participants/{user_id}`：发起人或群主静音/取消静音他人。
- 新增 `DELETE /group-dms/{id}/call/participants/{user_id}`：发起人或群主移出他人；被移出者收到 `GROUP_CALL_KICKED` 并断开。
- 客户端群通话浮窗展示参与者列表，权限内可逐人静音/取消静音与移出；本人被静音时自动关闭麦克风。
- 视频宫格改为 4 路分页，点击画面聚焦、再次点击还原；切换分页与聚焦状态本地保存。

**BREAKING**：无。新增字段与接口均为 additive。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `group-dm`：群通话参与者静音与移出。
- `commercial-voice`：群通话宫格分页与聚焦、参与者管理入口。

## Impact

- **后端**：`models/message.py`、`realtime/events.py`、`api/v1/group_dms.py`、Alembic `j1e2f3a4b5c6`。
- **客户端**：`net/api.rs`、`net/dto.rs`、`app.rs`、`ui/chat/group_call_panel.rs`。
- **验证**：pytest、ruff、cargo test、client-e2e。
