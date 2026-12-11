# Design

- 服务端按创建时间计算 `minutes_ago`，负值归 0。
- 客户端 `AuditRange` 提供 24h/7d/30d 分钟阈值。
- `audit_visible` 先类别、再时间、再关键词过滤。
- 本地演示条目 `minutes_ago=0`，始终包含在时间范围内。
