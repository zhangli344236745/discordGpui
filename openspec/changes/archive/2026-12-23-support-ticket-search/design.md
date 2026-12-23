# Design

- 纯函数 `support_ticket_matches_query(subject, body, query) -> bool`：查询去首尾空白转小写，空查询匹配全部；否则匹配主题或正文。
- 新增 `support_tickets_search: Entity<InputState>`（占位「搜索工单」），Change 事件触发重绘。
- 列表按关键词过滤，空状态区分「还没有提交过工单」与「没有匹配的工单。」。
