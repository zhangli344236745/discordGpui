# Design

## Context

`dnd_active` 目前只看本地小时；需要再加一个本地星期维度。libc `tm_wday` 为 0=Sunday，
可转换为周一=0。

## Goals / Non-Goals

**Goals：** 按星期控制；工作日/周末摘要；旧偏好兼容。

**Non-Goals：** 节假日、调休、按日期例外、多时段。

## Decisions

- 位掩码：`dnd_days: u8`，`1 << (weekday % 7)`，`weekday` 0=周一。
- `local_weekday()`：Unix 用 `tm_wday` 转换；非 Unix 由 epoch 天数推算。
- `dnd_active_on(start,end,hour,days,weekday)` = 星期命中 && 时间命中。
- 状态摘要：
  - 127 → 每天；0b0011111 → 工作日；0b1100000 → 周末；0 → 未选日期；
  - 其它列出「周一 · 周三」。
- 选择日期时若掩码非空则自动 `dnd_enabled=true`。
- 偏好新增 `dnd_days`，缺省（旧文件）保持 127。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 用户全不选导致永不生效 | 状态显示「未选日期」，提示里说明 |
| 时区/周起始差异 | 统一按本地周一为一周开始 |
| 与预设冲突 | 预设只改时间，不改日期 |
