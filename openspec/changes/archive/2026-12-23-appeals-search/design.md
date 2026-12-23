# Design

- 纯函数 `appeal_matches_query(name, reason, review_note, query) -> bool`：查询去首尾空白转小写，空查询匹配全部；否则匹配用户名称、申诉理由或审核意见。
- 新增 `server_appeals_search: Entity<InputState>`（占位「搜索申诉」），Change 事件触发重绘。
- 列表按关键词过滤，通过或拒绝仍使用申诉 ID；空状态区分「暂无申诉。」与「没有匹配的申诉。」。
