# Design

- 纯函数 `remember_recent_search(recent: &mut Vec<String>, query: &str)`：trim 后忽略空串，大小写不敏感去重插入首位，截断 8 条。
- `Preferences` 增加 `recent_searches: Option<Vec<String>>`；加载时倒序重放保持原顺序；快照保存；重置设置与演示重置清空。
- 搜索中心输入订阅：Change 走原逻辑；PressEnter（非 Shift）记录当前搜索词。
- `open_search_hit` 开头记录当前搜索词；`clear_recent_searches` 清空。
- `apply_recent_search(query, window, cx)` 写入 `search_center_input`、设置 query、执行 `run_search`、记录最近并通知。
- 搜索中心空查询分支在存在最近搜索时显示「最近搜索」标题、清空按钮与 chips（`search-recent-{index}`）。
