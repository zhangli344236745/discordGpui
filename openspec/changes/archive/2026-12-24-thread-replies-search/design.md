# Design

- 纯函数 `thread_reply_matches_query(author, text, query) -> bool`：查询去首尾空白转小写，空查询匹配全部；否则匹配回复人或正文。
- 新增 `thread_replies_search: Entity<InputState>`（占位「搜索话题回复」），Change 事件触发重绘。
- 回复以 `(原始索引, 回复)` 过滤，行 ID 保持 `thread-reply-{原始索引}`；空状态区分「还没有回复」与「没有匹配的回复。」。
