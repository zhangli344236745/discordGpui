# Proposal

## Why

探索页仍是本地演示数据：加入服务器只创建本地对象，不调用服务端；也没有标签、排序与分页，无法承载真实社区目录。

## What Changes

- 服务器新增 `tags`（最多 5 个）与分类更新接口，探索接口支持 `tag`、`sort=members|new`、`offset/limit`。
- 探索页打开时从服务端加载真实公开服务器，支持分页「加载更多」。
- 加入服务器走 `POST /discover/servers/{id}/join`，刷新结构并进入欢迎屏幕。
- 卡片展示标签；离线仍保留种子数据作为演示回退。

**BREAKING**：无。原有接口参数保持兼容，新增字段与查询参数均为 additive。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-growth`：服务器发现标签、排序与真实加入。

## Impact

- **后端**：`models/guild.py`、`schemas/guild.py`、`servers.py`、Alembic `r1c2d3e4f5a6`。
- **客户端**：DTO、水合、探索页、加入流程。
- **验证**：pytest、ruff、cargo test、client-e2e。
