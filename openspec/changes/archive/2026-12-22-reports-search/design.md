# Design

- 纯函数 `report_matches_query(reporter, reason, detail, query) -> bool`：查询去首尾空白转小写，空查询匹配全部；否则匹配举报人、原因或补充说明。
- 新增 `reports_search: Entity<InputState>`（占位「搜索举报」），Change 事件触发重绘。
- 举报列表在状态筛选结果上继续按关键词过滤，空状态区分「没有符合条件的举报」与「没有匹配的举报」。
