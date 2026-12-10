# Design

- DTO 已有 `created_at`，水合时写入模型。
- `display_time` 优先真实时间并截取 `MM-DD HH:MM`；缺失时回退序号相对时间。
- CSV 表头追加「时间」，字段转义复用现有逻辑。
