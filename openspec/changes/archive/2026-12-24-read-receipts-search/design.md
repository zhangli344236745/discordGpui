# Design

- 纯函数 `read_receipt_matches_query(name, query) -> bool`：查询去首尾空白转小写，空查询匹配全部，否则按读者名称包含匹配。
- 新增 `read_receipts_search: Entity<InputState>`（占位「搜索已读读者」），Change 事件触发重绘。
- 浮层读者列表按关键词过滤，行 ID 保持 `read-receipt-{原始索引}`，头部人数仍为总读者数；空状态显示「没有匹配的读者。」。
