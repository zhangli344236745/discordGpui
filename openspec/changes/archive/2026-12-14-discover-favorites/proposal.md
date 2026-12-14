# Proposal

## Why

发现页只能搜索和分类浏览，用户无法标记感兴趣的服务器；下次查找需要重新搜索。

## What Changes

- 服务器卡片新增收藏星标。
- 分类行新增「收藏」筛选。
- 收藏按服务器 ID 保存在客户端快照。
- 空收藏时筛选显示空状态。
- 复用现有卡片图标与搜索。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：发现页服务器收藏。

## Impact

- **客户端**：`app.rs`、`data/persist.rs`、`ui/discover.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
