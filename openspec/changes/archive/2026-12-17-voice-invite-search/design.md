# Design

- 新增 `voice_invite_search: Entity<InputState>`，占位「搜索好友」，在 `new` 中创建并订阅 `InputEvent::Change` 触发重绘。
- `toggle_voice_invite(window, cx)` 切换面板并清空搜索输入；调用点改为传入 `window`。
- 纯函数 `invite_friend_matches(name: &str, query: &str) -> bool`：trim + lowercase 后的子串匹配，空查询匹配全部。
- 面板过滤逻辑：先用查询过滤好友，再按在线优先与名称排序并截取 8 位；无结果文案区分是否在搜索。
