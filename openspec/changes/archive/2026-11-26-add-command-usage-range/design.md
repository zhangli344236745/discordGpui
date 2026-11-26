# Design

## Context

用量明细表已带 `created_at`。列表接口目前聚合全部明细，并回退到 `slash_commands.use_count`。

## Goals / Non-Goals

**Goals：** 按最近天数查看命令活跃度；范围与用户/频道细分一致。

**Non-Goals：** 自定义起止日期、按小时粒度、导出、图表。

## Decisions

- 后端参数 `range_days: Annotated[int, Query(ge=0, le=3650)] = 0`：
  - `0` 表示全部；
  - 否则在用户/频道聚合上追加 `created_at >= utcnow() - timedelta(days=N)`。
- 范围模式下的自定义命令总数取明细聚合；无明细则 0，不回退历史 `use_count`。
- 前端 `CommandUsageRange { All, Days7, Days30 }`，`days()` 映射为查询参数。
- 切换范围时移除 `commands_by_server` 缓存并重新请求，避免旧范围数据串台。
- 管理页用 `filter_chip` 展示范围，选中项高亮。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 切换范围频繁请求 | 只在范围变化时刷新；同一范围点击直接返回 |
| 老数据无明细，范围模式显示 0 | 符合语义；全部模式仍显示历史总数 |
| 参数非法 | FastAPI 校验 0..3650，越界返回 422 |
| 时区 | 统一用服务端 UTC 时间比较 |
