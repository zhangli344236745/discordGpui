# Design

- 复用纯函数 `friend_matches_query(name, activity, query)`，查询去首尾空白转小写并匹配好友名称或活动状态。
- 新增 `group_add_search: Entity<InputState>`（占位「搜索好友」），Change 事件触发重绘。
- 候选列表先过滤掉已在群内的成员，再按关键词过滤；点击「+ 添加」仍使用好友用户 ID，无匹配时显示「没有匹配的好友」。
