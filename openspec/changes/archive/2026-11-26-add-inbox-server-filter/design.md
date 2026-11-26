# Design

## Context

通知目标 `NotificationTarget::Channel { server, channel }` 已带服务器下标；私信与好友请求没有
服务器归属。收件箱现有 7 个来源筛选 chip。

## Goals / Non-Goals

**Goals：** 多服务器时按服务器收敛列表；已读/清除只作用于当前视图。

**Non-Goals：** 按服务器分别分页、记住上次选择、跨服务器聚合统计。

## Decisions

- 新增 `inbox_server_filter: Option<usize>`，`None` 为全部；打开收件箱时重置。
- 纯函数 `target_matches_server(target, filter)`：仅 `Channel` 匹配指定下标；
  私信/好友在 `Some(_)` 下不显示。
- 服务器 chip 只统计频道通知；多于一个服务器（或当前已选）时显示筛选行。
- `scoped = notifications.iter().filter(in_server)`：头部计数、来源 chip 计数、分组计数、
  列表全部基于 scoped，避免「显示 2 条但头部说 5 条」。
- `mark_all_notifications_read`：未筛选时仍用 `all=true`；筛选时收集该服务器未读通知 id，
  调用 `POST /notifications/read {ids}`。
- `clear_read_notifications` 只清除当前服务器内已读 key。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 服务器顺序变化导致下标失效 | 每次打开收件箱重置为「全部服务器」 |
| 用户误以为已读只清当前服务器 | 按钮文案带当前 scoped 条数，行为与视图一致 |
| 私信通知在服务器筛选下消失 | 「全部服务器」始终在筛选行第一位 |
