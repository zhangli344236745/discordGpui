# Design

## Context

`command_usages` 已有 `created_at`。列表接口已在做总数与用户/频道聚合，再加一个按天分组的
查询即可得到趋势，无需新表或迁移。

## Goals / Non-Goals

**Goals：** 一眼看出最近 N 天有没有人在用；与范围筛选一致。

**Non-Goals：** 交互式图表、按小时粒度、导出图片、跨服务器对比。

## Decisions

- `trend_days = range_days or 14`；日期序列从 `today - (trend_days-1)` 到今天，零填充。
- 查询 `func.date(created_at)` + `count`，按 `command_name, date` 分组；SQLite 返回字符串，
  PostgreSQL 返回 date，统一 `str(day)[:10]`。
- 响应每点 `{date:"YYYY-MM-DD", count:int}`，附 `trend_days`。
- UI 用 3px 宽小柱（gap 1px），高度 `2 + count/max*16`，最高 18px；无调用显示「暂无调用」。
- 30 根柱约 120px，能在命令卡片内单行展示。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 日期函数跨数据库差异 | 统一字符串化取前 10 位 |
| 命令很多时响应变大 | 每条最多 30 个点，点数固定且很小 |
| 峰值归一让低频也满格 | 同时显示「峰值 N」，不做误导性绝对高度 |
