# Design

- 纯函数 `scheduled_pending_matches(content, attachment_count, query, english) -> bool`：对 `scheduled_pending_preview` 结果做去空白、不区分大小写的包含匹配，空查询匹配全部。
- 状态 `schedule_search: Entity<InputState>`（占位「搜索定时消息」），Change 事件触发重绘；重置会话时清空。
- 弹层中先按查询过滤 `schedule_pending`，再区分「暂无待发送消息」与「没有匹配的定时消息」空状态；编辑与取消仍按原消息 ID 操作。
