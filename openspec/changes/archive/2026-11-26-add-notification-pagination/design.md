# Design

## Context

`GET /notifications` 支持 `kind`、`unread`、`before`、`limit`（≤100）并返回 `has_more`。
客户端此前只取默认第一页，`NOTIFICATION_CREATE` 刷新时又整体替换列表。

## Goals / Non-Goals

**Non-Goals：** 无限滚动自动加载、按类型分别分页、服务端删除通知。

**Goals：** 能看到更早通知；不重复、不丢项；与筛选/已读/清除共存。

## Decisions

- 游标使用当前 `backend_notifications.last().id`（服务端按 id 倒序返回）。
- 新增 `notification_has_more` / `notification_loading_more`：
  - 启动时按首页条数是否达到 30 推断；
  - 实时 `NOTIFICATION_CREATE` 刷新时采用 `page.has_more`；
  - 增量请求用返回的 `has_more` 覆盖。
- 增量结果先按现有 id 集合去重，再逐条转换（解析频道/私信目标）后追加，保持顺序为
  「新 → 旧」。
- 按钮放在收件箱列表末尾（空筛选结果时也显示），加载中禁用重复请求。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 实时刷新把已加载的旧页清掉 | 与既有刷新语义一致；用户可再次加载 |
| 启动时恰好 30 条但已无更多 | 点一次得到空页后自动隐藏按钮 |
| 加载过程中列表被刷新 | 去重按 id 合并，不会重复展示 |
