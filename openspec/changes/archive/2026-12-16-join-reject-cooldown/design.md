# Design

- `decided_at` 记录通过/拒绝时间；`reject_reason` 仅拒绝时写入。
- `guild_admin.join_request_cooldown_seconds` 统一计算剩余秒数，兼容 SQLite 无时区时间。
- 冷却中对发现页与邀请接受都返回 403，消息包含约需等待小时数。
- 冷却结束后复用原记录重置 pending 并清空来源邀请（发现页路径会按新入口写入）。
