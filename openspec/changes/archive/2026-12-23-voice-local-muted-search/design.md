# Design

- 纯函数 `voice_local_muted_matches(name, query) -> bool`：查询去首尾空白转小写，空查询匹配全部，否则按成员名称包含匹配。
- 新增 `voice_local_muted_search: Entity<InputState>`（占位「搜索已静音成员」），Change 事件触发重绘。
- 已排序的本地静音成员列表按关键词过滤，取消静音仍按成员名生效；空状态区分「没有本地静音的成员」与「没有匹配的已静音成员。」。
