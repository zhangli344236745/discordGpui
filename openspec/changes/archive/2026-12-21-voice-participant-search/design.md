# Design

- 纯函数 `participant_matches_query(name: &str, query: &str) -> bool`：trim + lowercase 子串匹配，空查询匹配全部。
- 新增 `voice_room_search: Entity<InputState>`（占位「搜索参与者」），`new` 创建并订阅 `InputEvent::Change` 通知重绘。
- voice_room 参与者行：
  - 本人行仅当查询为空或匹配「你」/当前显示名时显示；
  - 其他参与者按 `participant_matches_query` 过滤；无匹配且无本人行时显示「没有匹配的参与者」。
  - 搜索输入位于视频区域与参与者列表之间。
