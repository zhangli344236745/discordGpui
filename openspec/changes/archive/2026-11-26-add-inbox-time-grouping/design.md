# Design

## Context

服务端通知返回 `created_at`，但客户端 `Notification` 只保留了 `HH:MM` 字符串。客户端没有
日期库依赖，已有 `civil_from_days` 可用于把 UTC 天数转成年月日。

## Goals / Non-Goals

**Goals：** 按自然日分组；今天/昨天优先；跨年可读。

**Non-Goals：** 按本地时区换算、按小时分组、折叠历史日期。

## Decisions

- `Notification.created_at: String`：服务端通知保留 ISO，本地聚合为空。
- `current_utc_day()`：`SystemTime` 秒数整除 86400。
- `notification_day_label(created_at, today_days)`：
  - 取前 10 位 `YYYY-MM-DD`，非法或为空 → 「最近」；
  - 与今天的日期串比较 → 「今天」；与 `today_days - 1` → 「昨天」；
  - 同年 → 「M月D日」，跨年 → 「YYYY年M月D日」。
- UI 不再按来源类型分组（每行本身已显示来源标签），改为按日期分组；组头显示条数。
- 分组在 scoped（服务器 + 来源筛选）之后统计。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 时区差异导致跨天边界不准 | 统一按 UTC 分组，与服务端时间一致；后续可换成本地时区 |
| 本地演示通知没有时间 | 归入「最近」，不丢条目 |
| 列表顺序错乱产生重复组头 | 服务端按时间倒序；同一天连续出现 |
