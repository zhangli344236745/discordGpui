# Design

- 纯函数 `group_member_matches(name, query) -> bool`：查询去首尾空白转小写，空查询匹配全部，否则按成员名称包含匹配。
- 新增 `group_members_search: Entity<InputState>`（占位「搜索群成员」），Change 事件触发重绘。
- 成员列表按关键词过滤，操作仍按成员 ID 生效；空状态区分无成员与「没有匹配的成员。」。
