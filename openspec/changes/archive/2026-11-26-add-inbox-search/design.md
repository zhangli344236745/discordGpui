# Design

## Context

收件箱已有 `inbox_filter`（来源）与 `inbox_server_filter`，列表在 UI 侧过滤。增加一个
`inbox_query` 即可复用现有过滤链。

## Goals / Non-Goals

**Goals：** 快速按关键词找通知；计数与分组跟随搜索结果。

**Non-Goals：** 模糊拼音、跨账号搜索、搜索历史。

## Decisions

- `inbox_search: Entity<InputState>` + `inbox_query: String`，输入变化时同步。
- 纯函数 `notification_matches_query(title, body, query)`：空查询匹配全部，其余小写包含匹配。
- 过滤顺序：服务器 → 关键词 → 来源 → 未读；`searched` 作为头部与 chip 计数来源。
- 服务器 chip 仍基于全部通知，方便切换；其他计数随关键词收窄。
- 搜索框右侧在有内容时显示「清除」，同时清空输入与过滤词。
- 空状态优先提示「没有匹配的通知」。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 大列表每次输入全量扫描 | 通知数量有限；仅字符串包含，成本低 |
| 搜索后误点「全部已读」清空其他通知 | 已读操作仍按服务器范围，不按关键词；后续可再收窄 |
| 输入框与过滤词不同步 | 清除按钮同时设置 InputState 与 query |
