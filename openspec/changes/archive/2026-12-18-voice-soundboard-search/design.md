# Design

- 纯函数 `soundboard_sound_matches(name: &str, query: &str) -> bool`：trim + lowercase 子串匹配，空查询匹配全部。
- 新增 `soundboard_search: Entity<InputState>`（占位「搜索音效」），`new` 中创建并订阅 `InputEvent::Change` 触发重绘。
- 音板网格遍历 `soundboard_sounds.iter().enumerate().filter(...)`，仍用原始下标调用 `play_soundboard(index)`。
- 空态区分：无音效显示原提示；有音效但搜索无匹配显示「没有匹配的音效」。
