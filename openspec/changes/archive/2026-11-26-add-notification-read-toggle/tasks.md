# Tasks

## 1. 后端

- [x] 1.1 `POST /notifications/unread`（ids，仅本人）
- [x] 1.2 `NOTIFICATION_UPDATE` 事件与广播
- [x] 1.3 `test_notifications.py` 覆盖已读 → 未读

## 2. 客户端

- [x] 2.1 `api::mark_notifications_unread`
- [x] 2.2 `toggle_notification_read` 本地/服务端一致
- [x] 2.3 行布局拆分，「标为未读」不触发跳转
- [x] 2.4 处理 `NOTIFICATION_UPDATE` 刷新

## 3. 验证

- [x] 3.1 `pytest tests/test_notifications.py` 通过
- [x] 3.2 `cargo test` 通过
- [x] 3.3 `client-e2e.sh` 13 项不回归
- [x] 3.4 `openspec validate add-notification-read-toggle --strict` 通过
