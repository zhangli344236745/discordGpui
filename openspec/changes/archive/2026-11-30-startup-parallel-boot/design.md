# Design

## Context

`fetch_boot` 先串行取 me 与 servers，再取 notifications 与 bookmarks，然后按服务器串行拉取结构。前四个请求互不依赖。

## Goals / Non-Goals

**Goals：** 减少首屏串行 RTT；失败语义不变；不改变后续水合顺序。

**Non-Goals：** 按服务器并行（后续专项）、缓存预热、请求合并为聚合接口。

## Decisions

- 使用 `futures_util::try_join!` 并发四个请求，类型显式标注。
- `futures-util` 从可选依赖改为常驻，feature 不再声明 `dep:futures-util`。
- 之后仍按原顺序处理服务器树、成员、角色、权限与水合。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 并发请求压测 | 仅 4 个轻量 GET，启动一次 |
| 错误语义变化 | `try_join!` 任一失败即返回错误，与串行一致 |
| 依赖体积 | futures-util 已在依赖树中，改为必选影响很小 |
