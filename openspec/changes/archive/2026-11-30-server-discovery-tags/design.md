# Design

## Context

`Server` 已有 `is_public/category/member_count`；`/discover/servers` 支持关键词与分类但无分页/标签；客户端探索页只读 `seed_discover_servers()`，加入时本地造服务器。

## Goals / Non-Goals

**Goals：** 真实目录数据；标签过滤；稳定排序与分页；真实加入。

**Non-Goals：** 全文描述搜索、推荐算法、服务器审核上架、标签自动补全、跨页总数。

## Decisions

- **字段**：`servers.tags JSON`，PATCH 接受最多 5 个去重标签，`category` 可更新。
- **过滤**：`tag` 同时匹配分类与 JSON 标签；SQLite/Postgres 使用 JSON 文本包含匹配。
- **排序**：`members` 按成员数降序，`new` 按创建时间降序。
- **分页**：`offset/limit`，客户端以返回数量等于 limit 判断还有下一页。
- **客户端**：打开探索页先清空并拉第一页；滚动底部「加载更多」追加；本地筛选作用于已加载数据。
- **加入**：在线调用 join 接口并设置 `pending_server_id`，随后 `refresh_structure` 选中新服务器；离线保留原演示逻辑。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| JSON 标签包含匹配 | 固定写入格式，匹配带引号完整标签 |
| 空标签 | PATCH 过滤空串并去重 |
| 加入后结构未及时刷新 | 复用既有 pending_server_id 与水合流程 |
| 离线体验 | 保留种子数据与本地加入回退 |
