# Design

## Context

通知已读由 `notifications.read` 字段与未读计数共同决定；客户端还有本地 `read_notifications`
集合用于无后端时的聚合通知。此前只有「批量/全部已读」，没有反向操作。

## Goals / Non-Goals

**Goals：** 单条恢复未读；多端同步；不误改他人通知。

**Non-Goals：** 未读全部、按服务器清空未读、通知删除。

## Decisions

- 后端新增 `POST /notifications/unread`，复用 `NotificationReadIn`，只接受非空 `ids`；
  `UPDATE ... WHERE user_id=调用者 AND id IN (...)` 保证越权无效。
- 每次更新向该用户 outbox 写 `NOTIFICATION_UPDATE {id}`；客户端复用
  `NOTIFICATION_CREATE` 的刷新逻辑拉取第一页。
- 客户端 `toggle_notification_read(index)`：
  - 已读 → 从 `read_notifications` 移除 key、把 `backend_notifications.read` 置 false、
    异步 `POST /notifications/unread`；
  - 未读 → 既有 `mark_notification_read` + `sync_notification_read`。
- UI 行拆成「可点击内容区 + 右侧标为未读按钮」，避免嵌套点击同时触发跳转；
  只有已读条目显示该按钮。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 嵌套按钮误触发跳转 | 内容区独立 `on_click`，按钮是同级的兄弟节点 |
| 本地已读集合与服务端不一致 | 切换时同时更新两处，并以服务端刷新为准 |
| 越权 id | 更新语句强制 `user_id` 条件，只回写调用者的通知 |
