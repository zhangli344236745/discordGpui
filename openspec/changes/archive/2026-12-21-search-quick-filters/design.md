# Design

- 纯函数 `append_search_token(query: &str, token: &str) -> String`：trim；若已有空白分隔 token 相等则返回原 query（trim 后）；否则以空格拼接。
- `DiscordApp::apply_search_token(token, window, cx)`：拼接查询、写入输入框、更新 `search_center_query`、调用 `run_search` 并通知。
- 搜索中心空查询分支显示「快捷筛选」行，固定顺序：has:image / has:attachment / has:link / has:reaction / has:edited / pinned:true / after:today；id `search-quick-{token}`。
