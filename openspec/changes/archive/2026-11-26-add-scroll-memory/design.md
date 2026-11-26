# Design

## Context

消息滚动容器混排了「加载更早」按钮、作者分组间距、未读分隔线和消息行。直接保存
`top_item()` 的数字在加载新消息后会失效，因此要保存消息 id。

## Goals / Non-Goals

**Goals：** 切回会话恢复大致阅读位置；有未读时不被旧位置干扰；随时可回到底部。

**Non-Goals：** 跨重启持久化、按像素偏移恢复、多个历史锚点。

## Decisions

- `scroll_memory: HashMap<会话键, 消息 id>`，仅内存；退出登录清空。
- 切换前 `remember_scroll_position`：
  - 搜索过滤中、已在底部时不记（并删除旧记忆）；
  - 用 `scroll_item_message_index` 把 `top_item()` 换算成最近的消息下标，保存其 id。
- `position_after_open` 顺序：待定位搜索结果 → 未读分隔线 → 记忆位置 → 底部。
  记忆位置若正好是最后一条，则直接到底。
- `has_remembered_position`：记忆 id 存在且不等于当前最后一条，用于显示「回到最新」。
- 滚到底或点击「回到最新」/「跳到最新」时删除记忆。
- 纯函数 `scroll_item_message_index` 覆盖加载更早、分组间距、分隔线三种占位。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 记忆消息已被删除/不在当前窗口 | 找不到就回到底部，不报错 |
| 用户其实想看最新 | 右下角「回到最新」一键到底 |
| 有未读时恢复旧位置会遮住新消息 | 未读分隔线优先级更高 |
