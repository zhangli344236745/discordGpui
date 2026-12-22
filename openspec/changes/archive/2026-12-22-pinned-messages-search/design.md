# Design

- 纯函数 `pinned_message_matches_query(author, text, query) -> bool`：查询去首尾空白转小写，空查询匹配全部；否则匹配作者或正文包含关键字。
- 状态 `pins_search: Entity<InputState>`（占位「搜索置顶消息」），Change 事件触发重绘；重置会话时清空。
- 面板保留 `(原始序号, 消息)` 对进行过滤，确保「取消置顶」调用 `unpin_at(original_index)` 仍命中正确消息；空状态区分「没有置顶消息」与「没有匹配的置顶消息」。
