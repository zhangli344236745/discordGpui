# Design

- 纯函数 `message_request_matches_query(request: &MessageRequest, query: &str) -> bool`：查询去首尾空白并转小写，空查询匹配全部；否则匹配发送者或预览包含关键字。
- `DiscordApp::visible_message_requests(query)` 与 `request_count_for(filter, query)` 统一应用状态筛选与关键词匹配，保证列表与 chip 计数一致。
- 面板新增 `message_request_search: Entity<InputState>`（占位「搜索消息请求」），Change 事件触发重绘；无匹配时按查询是否为空显示不同空状态。
