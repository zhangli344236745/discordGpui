# Design

- 纯函数 `join_request_matches_query(request: &JoinRequestDto, query: &str) -> bool`：查询去首尾空白转小写，空查询匹配全部；否则匹配申请人名称、问题、回答、整组问题与整组回答。
- 新增 `join_requests_search: Entity<InputState>`（占位「搜索加入申请」），Change 事件触发重绘。
- 列表以 `(原始索引, 申请)` 过滤，拒绝/通过仍使用原索引对应的申请 ID；空状态区分「没有待处理申请」与「没有匹配的加入申请。」。
