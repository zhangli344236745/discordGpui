# Design

## Context

`GET /dms/{id}/messages` 已支持 `before/after/limit` 与 `has_more`，但客户端 `ensure_dm_loaded`
只取最近 50 条，且 `load_older_messages` 只处理频道；私信因此没有历史入口，也无法安全裁剪。

## Goals / Non-Goals

**Goals：** 私信可向上翻页；长会话内存有界且历史可恢复。

**Non-Goals：** 私信消息跳转/搜索定位改造、服务端游标改版、跨会话统一收件箱。

## Decisions

- **状态按好友**：`dm_has_more: HashMap<String,bool>`，切换私信互不影响。
- **分页游标**：使用当前最早消息 id（服务端按 `id < before` 过滤，id 可排序）。
- **去重前插**：按 id 或 `client_nonce` 去重，`older.append(existing)` 保持旧→新顺序，
  并重新解析回复引用。
- **共享加载态**：复用 `loading_older`，避免频道/私信同时发起分页。
- **裁剪开关**：与频道一致，仅贴底裁剪；裁剪后把 `dm_has_more` 置 true，顶部按钮可回填。
- **打开会话**：`ensure_dm_loaded` 把服务端 `has_more` 写入状态；失败仍允许重试（移除 loaded 标记）。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 游标为空（全是乐观消息） | 不发起请求，等待服务端消息 |
| 重复加载 | 首次按 id/nonce 去重 |
| 裁剪后位置丢失 | 仅贴底裁剪，并立即滚到底 |
| 私信与频道共用 loading | 单入口串行，避免并发分页 |
