# Design

## Context

`_summary` 是单群实现：`_members`、viewer 成员、未读 count、最后消息。列表接口循环调用，查询数 O(群数)。

## Goals / Non-Goals

**Goals：** 群列表查询数与群数解耦；单群与列表完全同构。

**Non-Goals：** 分页策略调整、跨用户缓存、未读改为物化计数。

## Decisions

- **成员**：`GroupDmMember JOIN User` 一次查询，按 `joined_at` 排序后分组。
- **未读**：消息 JOIN viewer 成员行，按群 `GROUP BY COUNT`，条件与单群实现一致（未读游标、排除自己、排除删除）。
- **最后消息**：先用 `MAX(id) GROUP BY group_id` 子查询，再按 id 取回消息，两次查询。
- **入口**：`_summaries` 批量构建；`_summary` 委托批量函数取首项。
- **兼容**：名称回退、成员列表、last_message 类型文案保持原逻辑。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| SQLite 字符串 id 比较 | 与既有 `>` 游标一致，id 长度固定 |
| 大量群 IN 查询 | 列表上限 100，参数可控 |
| 子查询跨库差异 | 使用标准 SQL `MAX` + `IN`，Postgres/SQLite 均支持 |
| 回归阈值 | 实际约 5~6 次，阈值 10 仍有捕获 N+1 的空间 |
