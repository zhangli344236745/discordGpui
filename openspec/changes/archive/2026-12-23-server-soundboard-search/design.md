# Design

- 复用纯函数 `soundboard_sound_matches(name, query)`：查询去首尾空白转小写，空查询匹配全部，否则按名称包含匹配。
- 新增 `server_soundboard_search: Entity<InputState>`（占位「搜索音效」），Change 事件触发重绘。
- 列表以 `(原始索引, 音效)` 过滤，删除仍使用原索引对应的音效 ID；空状态区分「还没有音效」与「没有匹配的音效」。
