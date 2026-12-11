# Design

- `older_than_days` 为空保持原全量清空行为。
- 启用清理时删除 `created_at < now - days`，返回数量。
- 清理动作本身写入审计，方便追溯。
- 客户端在线后刷新结构；离线按分钟数保留近期条目。
