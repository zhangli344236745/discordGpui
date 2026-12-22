# Design

- 纯函数 `server_emoji_matches(name, query) -> bool` 与 `server_command_matches(name, description, response, query) -> bool`：查询去首尾空白转小写，空查询匹配全部，否则按对应字段包含匹配。
- 新增 `emoji_search` 与 `command_search: Entity<InputState>`（占位「搜索表情」「搜索命令」），Change 事件触发重绘。
- 列表以 `(原始索引, 项)` 过滤，删除操作仍使用原索引对应的 ID；空状态区分「没有数据」与「没有匹配」。
