# Proposal

## Why

收件箱只能整条打开或全部已读，误点后无法把某条重新标为未读；排查消息时也不方便留一个「待看」
标记。

## What Changes

- 已读通知右侧出现「标为未读」，点击后恢复未读圆点与角标。
- 新增 `POST /notifications/unread`（仅 ids），只更新调用者自己的通知。
- 新增 Gateway 事件 `NOTIFICATION_UPDATE`，多端收到后刷新收件箱。
- 未读 → 已读仍走既有 `POST /notifications/read`；本地与服务器状态保持一致。

**BREAKING**：无。新增端点与事件，旧客户端不受影响。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `search-and-notifications`：补充「通知单条已读/未读切换」要求。

## Impact

- **后端**：`server/app/api/v1/notifications.py`、`server/app/realtime/events.py`、
  `server/tests/test_notifications.py`。
- **客户端**：`src/net/api.rs`、`src/app.rs`、`src/ui/chat/inbox_panel.rs`、`README.md`。
- **验证**：`pytest tests/test_notifications.py`、`cargo test`、`client-e2e.sh`。
