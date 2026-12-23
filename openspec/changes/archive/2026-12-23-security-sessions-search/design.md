# Design

- 纯函数 `security_session_matches_query(device, ip, query) -> bool`：查询去首尾空白转小写，空查询匹配全部；否则匹配设备名称或 IP。
- 新增 `security_sessions_search: Entity<InputState>`（占位「搜索已登录设备」），Change 事件触发重绘。
- 列表以 `(原始索引, 会话)` 过滤，撤销按钮仍使用原索引对应的会话 ID；空状态区分「正在加载/没有其它会话」与「没有匹配的已登录设备。」。
