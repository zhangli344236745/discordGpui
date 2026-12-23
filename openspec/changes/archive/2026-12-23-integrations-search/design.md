# Design

- 纯函数 `integration_name_matches(name, query) -> bool`：查询去首尾空白转小写，空查询匹配全部，否则按名称包含匹配。
- 新增 `bot_list_search` 与 `webhook_list_search: Entity<InputState>`（占位「搜索机器人」「搜索 Webhook」），Change 事件触发重绘。
- 两个列表以 `(原始索引, 项)` 过滤，撤销按钮仍使用原索引对应的 ID；空状态区分「还没有数据」与「没有匹配」。
