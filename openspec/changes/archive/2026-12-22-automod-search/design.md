# Design

- 纯函数 `automod_rule_matches(name, description, keywords, query) -> bool`：查询去首尾空白转小写，空查询匹配全部；否则匹配名称、描述或任一关键词。
- 新增 `automod_search: Entity<InputState>`（占位「搜索规则」），Change 事件触发重绘。
- 规则列表以 `(原始索引, 规则)` 过滤，选择与操作仍使用规则名；空状态区分「没有规则」与「没有匹配的规则」。
