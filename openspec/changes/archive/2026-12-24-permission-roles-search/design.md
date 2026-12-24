# Design

- 复用纯函数 `role_matches_query(name, query)`：查询去首尾空白转小写，空查询匹配全部，否则按名称包含匹配。
- 新增 `permission_role_search: Entity<InputState>`（占位「搜索角色」），Change 事件触发重绘。
- 角色标签以 `(原始索引, 角色)` 过滤，标签 ID 与点击切换仍使用原始索引对应角色；空状态区分「无角色」与「没有匹配的角色。」。
