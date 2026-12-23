# Design

- 纯函数 `event_subscription_matches(url, events, query) -> bool`：查询去首尾空白转小写，空查询匹配全部；否则匹配 URL 或任一订阅事件名。
- 新增 `eventsub_search: Entity<InputState>`（占位「搜索事件订阅」），Change 事件触发重绘。
- 列表按关键词过滤，删除仍使用订阅 ID；空状态区分「还没有事件订阅。」与「没有匹配的事件订阅。」。
