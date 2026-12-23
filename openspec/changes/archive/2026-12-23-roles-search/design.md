# Design

- 纯函数 `role_matches_query(name, query) -> bool`：查询去首尾空白转小写，空查询匹配全部，否则按名称包含匹配。
- 新增 `role_search: Entity<InputState>`（占位「搜索角色」），Change 事件触发重绘。
- 列表以 `(原始索引, 角色)` 过滤：选择、上移/下移与拖拽放置仍使用原始索引，因此过滤状态下排序语义保持正确；空状态区分「无角色」与「没有匹配的角色。」。
