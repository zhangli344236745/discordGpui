# Proposal

## Why

群通话参与者列表只显示管理员静音状态：看不到谁关了麦、谁开了摄像头、谁正在共享屏幕；加入通话后本端麦克风/摄像头状态也不会同步给其他成员。

## What Changes

- 群通话参与者新增 `mic_on`、`camera_on`、`screen_on` 持久化字段。
- 新增 `PATCH /group-dms/{id}/call/state`，已加入成员上报自身麦克风/摄像头/共享状态。
- 通话响应与 `GROUP_CALL_UPDATE` 携带三项状态。
- 客户端切换麦克风、摄像头、共享/暂停时同步状态；加入/发起通话后立即上报一次。
- 参与者列表展示闭麦、摄像头、屏幕共享图标，共享者显示「共享中」。

**BREAKING**：无。新字段与新接口均为 additive。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `group-dm`：群通话参与者媒体状态同步与展示。

## Impact

- **后端**：`models/message.py`、`api/v1/group_dms.py`、Alembic `m1b2c3d4e5f6`。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/chat/group_call_panel.rs`。
- **验证**：pytest、ruff、cargo test、client-e2e。
