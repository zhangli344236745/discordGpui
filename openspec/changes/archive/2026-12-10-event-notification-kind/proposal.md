# Proposal

## Why

活动提醒、开始与回顾通知与消息提醒共用 `reminder` 类型，收件箱无法单独筛选活动通知，图标与标签也不准确。

## What Changes

- 活动通知改用 `kind=event`。
- 客户端新增 `NotificationKind::Event` 与「活动」筛选。
- 通知图标使用日历，标签「活动」。
- 收件箱筛选标签接入 i18n，补齐通知类型英文。
- 更新接口测试与筛选单元测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：活动通知类型。
- `client-platform`：活动通知筛选与标签。

## Impact

- **服务端**：`services/event_reminders.py`、pytest。
- **客户端**：`data/models.rs`、`app.rs`、`net/hydrate.rs`、`ui/chat/inbox_panel.rs`、`i18n.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
