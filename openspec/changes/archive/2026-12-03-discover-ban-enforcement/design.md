# Design

- 复用 `guild_admin.is_banned(db, server_id, user_id)`。
- 在服务器公开性检查后、创建成员前检查。
- 返回 `403`、`MISSING_PERMISSION`、文案「你已被该服务器封禁，无法通过发现页加入」。
- 已封禁但仍是成员的历史数据同样拒绝加入流程。
