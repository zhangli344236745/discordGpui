# Design

- `audit_visible` 在类别筛选后应用关键词过滤。
- 关键词拼接 actor/action/detail 小写包含匹配。
- 类别计数仍为全量，不受搜索影响。
- CSV 导出复用 `audit_visible`，自动跟随搜索。
