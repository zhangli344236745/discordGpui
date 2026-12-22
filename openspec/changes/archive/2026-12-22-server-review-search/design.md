# Design

- 纯函数 `server_review_matches_query(name, description, owner, query) -> bool`：查询去首尾空白转小写，空查询匹配全部；否则匹配名称、描述或所有者名称。
- 新增 `server_review_search: Entity<InputState>`（占位「搜索待审服务器」），Change 事件触发重绘。
- 列表以 `(原始索引, 服务器)` 过滤，通过/拒绝操作仍使用原索引对应的服务器 ID；空状态区分「当前没有待审服务器。」与「没有匹配的待审服务器。」。
