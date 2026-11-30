# Proposal

## Why

群通话来电浮层只能手动忽略且不留痕迹：发起人不知道谁看到了邀请、谁拒绝或未接听；浮层也会一直停留。

## What Changes

- 发起通话时为其他成员建立邀请记录（pending），加入后标记 accepted。
- 新增 `POST /group-dms/{id}/call/decline`，记录 `declined`（主动忽略）或 `timeout`（45 秒未响应）。
- 通话响应携带 `invites`（成员与状态），发起人可在浮窗查看待响应/已拒绝/未接听。
- 客户端来电浮层显示 45 秒倒计时；点击忽略或超时自动关闭并提交对应原因。

**BREAKING**：无。邀请为独立表，接口与字段均为 additive。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `group-dm`：群通话邀请状态记录。
- `commercial-voice`：来电倒计时与超时自动忽略。

## Impact

- **后端**：`models/message.py`、`api/v1/group_dms.py`、Alembic `k1f2a3b4c5d6`。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/group_call_invite.rs`、`ui/chat/group_call_panel.rs`。
- **验证**：pytest、ruff、cargo test、client-e2e。
