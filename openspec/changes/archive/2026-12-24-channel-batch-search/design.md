# Design

- 纯函数 `channel_perm_batch_matches(name, query) -> bool`：查询去首尾空白转小写，空查询匹配全部，否则按频道名称包含匹配。
- 新增 `channel_perm_batch_search: Entity<InputState>`（占位「搜索频道」），Change 事件触发重绘。
- 批量频道列表按关键词过滤，勾选与批量应用仍按频道名生效；空状态区分无频道与「没有匹配的频道。」。
