# Design

- 纯函数 `remove_recent_search(recent: &mut Vec<String>, query: &str) -> bool`：查找并移除匹配项，返回是否移除。
- `DiscordApp::remove_recent_search(query, cx)` 调用纯函数并通知；偏好快照自动保存。
- 最近搜索 chip 拆为名称点击区（`search-recent-{index}`）与 × 按钮（`search-recent-remove-{index}`）。
