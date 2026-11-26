# Tasks

## 1. 数据

- [x] 1.1 `Notification.created_at`（水合、服务端映射、本地聚合）
- [x] 1.2 `current_utc_day` 与 `notification_day_label`
- [x] 1.3 日期标签单测（今天/昨天/同年/跨年/空）

## 2. UI

- [x] 2.1 日期分组标题与条数
- [x] 2.2 筛选后按 scoped 统计
- [x] 2.3 移除来源类型分组头，保留每行来源标签

## 3. 验证

- [x] 3.1 `cargo test` 通过
- [x] 3.2 `client-e2e.sh` 13 项不回归
- [x] 3.3 `openspec validate add-inbox-time-grouping --strict` 通过
