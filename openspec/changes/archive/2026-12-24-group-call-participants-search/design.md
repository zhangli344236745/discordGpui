# Design

- 纯函数 `group_call_participant_matches(name, query) -> bool`：查询去首尾空白转小写，空查询匹配全部，否则按参与者名称包含匹配。
- 新增 `group_call_participants_search: Entity<InputState>`（占位「搜索参与者」），Change 事件触发重绘。
- 参与者管理列表按关键词过滤，静音与移出仍使用参与者 ID；空状态显示「没有匹配的参与者。」。
