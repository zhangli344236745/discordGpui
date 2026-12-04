# Proposal

## Why

应用目录只能按列表浏览，安装前看不到应用需要哪些权限，也没有搜索与分类筛选；开发者无法声明 scope/权限，安装令牌缺少授权记录。

## What Changes

- 应用新增 `scopes` 与 `permissions` 清单，创建/更新时校验合法值。
- 安装应用时向服务器管理员展示权限；可提交声明权限的子集，服务端记录到安装令牌。
- 应用目录支持关键词搜索、分类筛选与排序（热门 / 最新 / 名称）。
- 开发者页新增权限多选；应用列表显示权限数量。
- 服务器设置应用目录新增搜索框与分类筛选，并展示每个应用的权限。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-bots`：应用权限清单、安装授权与目录搜索。

## Impact

- **服务端**：`models/integration.py`、`api/v1/bots.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/settings/pages.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
