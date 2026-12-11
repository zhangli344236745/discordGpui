# Proposal

## Why

设置最近访问只在当前进程有效，重启客户端后丢失；常用管理员需要每次重新查找。

## What Changes

- 设置分类枚举支持序列化。
- 客户端快照保存用户设置与服务器设置的最近访问列表。
- 启动恢复时读入并截断为 4 个。
- 旧快照缺字段时默认空。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：设置最近访问持久化。

## Impact

- **客户端**：`app.rs`、`data/persist.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
