# Design

## Context

现有 `DndSchedule` 同时承担“状态”和“预设”，无法表达任意整点。改为状态字段 + 预设快捷方式。

## Goals / Non-Goals

**Goals：** 任意整点起止；跨午夜；全天；旧偏好兼容。

**Non-Goals：** 分钟级、按星期几、多个时段、节假日。

## Decisions

- 状态：`dnd_enabled: bool`、`dnd_start_hour: u8`、`dnd_end_hour: u8`。
- `DndSchedule` 保留为预设：
  - `hours()` 返回起止；
  - `dnd_preset_active` 只在当前 enabled + 起止完全匹配时高亮。
- 纯函数 `dnd_active_at(start, end, hour)`：
  - `start == end` → 全天；
  - `start < end` → `[start, end)`；
  - `start > end` → 跨午夜两段。
- 时间调整 `shift_hour` 使用 `rem_euclid(24)` 回绕；调整即自动启用。
- 偏好：
  - 新增 `dnd_enabled/dnd_start_hour/dnd_end_hour`；
  - 旧 `dnd_schedule` 在新字段全缺时迁移为对应预设；
  - 导出写新字段、`dnd_schedule=None`。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 用户误设 start == end | 设置页说明“相同表示全天” |
| 旧偏好丢设置 | 保留 `dnd_schedule` 迁移路径 |
| 小时回绕不直观 | 显示 00:00–23:00，加减即时回绕 |
