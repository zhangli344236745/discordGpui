# Design

- 新成员：`joined_minutes <= 7*24*60`。
- 老成员：`joined_minutes >= 30*24*60`。
- 与角色筛选互斥，与搜索/排序/导出叠加。
- 计数使用现有 `member_count_of`。
