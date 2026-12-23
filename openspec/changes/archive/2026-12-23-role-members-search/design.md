# Design

- 纯函数 `role_member_matches(name, query) -> bool`：查询去首尾空白转小写，空查询匹配全部，否则按成员名称包含匹配。
- 新增 `role_member_search: Entity<InputState>`（占位「搜索成员」），Change 事件触发重绘。
- 列表以 `(原始索引, 成员)` 过滤，成员行 ID 与切换操作仍使用原始索引及成员名；空状态区分「无成员」与「没有匹配的成员。」。
