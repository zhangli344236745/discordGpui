# Design

- 纯函数 `friend_matches_query(name: &str, activity: &str, query: &str) -> bool`：query trim + lowercase；为空返回 true；命中 name 或 activity 小写包含。
- 状态：`friend_search_input: Entity<InputState>`（占位「搜索好友」，`new` 创建并订阅 `InputEvent::Change` 更新 `friend_query` 并通知）；`friend_query: String`。
- friends.rs：
  - header 右侧加入 Input；
  - Online 分支过滤 online/offline 双方，计数用过滤后长度，若搜索且双空显示「没有匹配的好友」；
  - request_section / blocked_section 在 `enumerate()` 后 `.filter` 保持原索引；All 分支过滤好友并按分组内过滤后数量展示/跳过无匹配分组，全部无匹配显示提示；
  - AddFriend 不受搜索影响。
