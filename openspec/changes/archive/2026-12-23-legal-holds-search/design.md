# Design

- 纯函数 `legal_hold_matches(kind, target_id, note, query) -> bool`：查询去首尾空白转小写，空查询匹配全部；否则匹配目标类型、目标 ID 或备注。
- 新增 `legal_holds_search: Entity<InputState>`（占位「搜索法务持有」），Change 事件触发重绘。
- 列表按关键词过滤，解除仍使用持有记录 ID；空状态区分「当前没有法务持有」与「没有匹配的法务持有。」。
