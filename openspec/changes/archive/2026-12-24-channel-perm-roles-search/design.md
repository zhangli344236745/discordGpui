# Design

- 复用纯函数 `role_matches_query(name, query)`：查询去首尾空白转小写，空查询匹配全部，否则按名称包含匹配。
- 新增 `channel_perm_role_search: Entity<InputState>`（占位「搜索角色」），Change 事件触发重绘。
- 角色列表按关键词过滤，点击仍按角色名选中；空状态区分无角色与「没有匹配的角色。」。
