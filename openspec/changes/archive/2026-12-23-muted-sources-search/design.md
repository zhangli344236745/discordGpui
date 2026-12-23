# Design

- 纯函数 `muted_target_matches(key, label, query) -> bool`：查询去首尾空白转小写，空查询匹配全部；否则匹配目标键或展示标签。
- 新增 `muted_targets_search: Entity<InputState>`（占位「搜索已静音来源」），Change 事件触发重绘。
- 列表以 `(原始索引, 键, 标签)` 过滤，取消静音仍使用目标键；空状态区分「没有被静音的通知来源」与「没有匹配的已静音来源。」。
