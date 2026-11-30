# Design

## Context

`summary` 是单会话实现，列表接口逐条调用。每项包含伙伴信息、最后消息、未读、置顶、草稿与关闭状态。

## Goals / Non-Goals

**Goals：** 列表查询常数级；单会话与列表同构；未读语义不变。

**Non-Goals：** 私信索引调整、跨请求缓存、游标分页。

## Decisions

- **伙伴**：收集 partner_id 后一次 `User IN` 查询。
- **最后消息**：按 `last_message_id` 一次查询并映射。
- **草稿**：按 `dm:{id}` scope 一次分组计数。
- **未读**：为每个会话构造 `dm_id + last_read` 条件，用 `OR` 合并后一次 `GROUP BY`。
- **入口**：`summaries` 返回列表，`summary` 取首项；列表接口直接使用批量结果。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 会话很多时 OR 条件变长 | 当前私信列表规模可控；后续可改窗口函数 |
| 字符串 id 比较 | 与既有未读游标逻辑一致 |
| 草稿 scope 拼接 | 与现有 `dm:{id}` 约定一致 |
