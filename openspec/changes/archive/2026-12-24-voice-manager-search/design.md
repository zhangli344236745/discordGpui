# Design

- 纯函数 `voice_manager_matches(author, tags, query) -> bool`：查询去首尾空白转小写，空查询匹配全部；否则匹配发送者或任一标签。
- 新增 `voice_manager_search: Entity<InputState>`（占位「搜索语音消息」），Change 事件触发重绘。
- 列表按关键词过滤，勾选状态与批量操作仍按消息 ID 生效；空状态显示「没有匹配的语音消息。」。
