# Design

- 复用 outbox：业务提交前 `outbox.queue(db, "user", user_id, SERVER_FOLDERS_UPDATE, {})`，commit 后投递。
- 空载荷让客户端统一 `GET /users/@me/server-folders`，避免事件与数据库顺序不一致。
- 客户端在 `BOOKMARK_UPDATE` 旁增加分支，调用现有 `refresh_server_folders`。
- 发起设备也会收到事件并重新拉取一次，用于与服务端最终状态对齐。
