# Design

## Context

消息提示音入口在 `should_play_message_sound`。本地时间可用 `libc::localtime_r` 读取，避免引入
chrono 等完整时间库。

## Goals / Non-Goals

**Goals：** 固定夜间时段免打扰；跨午夜正确；偏好持久化。

**Non-Goals：** 自定义任意起止时间、按天/工作日规则、免打扰来电、服务端 DND 状态同步。

## Decisions

- `DndSchedule { Off, Night2208, Night2307, Midnight09 }`：
  - `key()` 用于偏好文件（off/22-8/23-7/0-9）；
  - `is_active(hour)` 支持 `start > end` 的跨午夜区间，结束时刻不包含。
- `local_hour()`：Unix 用 `libc::localtime_r`，其它平台退回 UTC。
- `should_play_message_sound` 在提示音开关之后增加 `dnd_active()` 判定。
- 不拦截来电铃声，`play_call` 路径不变。
- 偏好新增 `dnd_schedule` 可选字段，导出/导入/自动保存自然覆盖。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 平台差异 | 仅 macOS/Unix 为主要目标；非 Unix 退 UTC |
| 仅整点预设不够灵活 | 先覆盖常见夜间时段，后续可加自定义输入 |
| 用户以为 DND 会静音来电 | 设置页明确说明来电铃声不受影响 |
| 时区变化 | 每次判断都取当前本地小时，不缓存偏移 |
