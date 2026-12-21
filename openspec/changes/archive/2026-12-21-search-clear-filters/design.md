# Design

- 纯函数 `strip_search_filters(query: &str) -> String`：按空白切分；若 token 以 `from:` / `has:` / `before:` / `after:` / `in:` / `mentions:` / `pinned:` 开头且前缀后有字符则丢弃；其余保留并以单空格拼接。
- `DiscordApp::clear_search_filters(window, cx)`：next = strip(query)；写入 `search_center_input`、更新 `search_center_query`、调用 `run_search` 并通知。
- 搜索中心 applied filter row 在 chips 后新增「清除全部」按钮（id `search-filters-clear`）。
