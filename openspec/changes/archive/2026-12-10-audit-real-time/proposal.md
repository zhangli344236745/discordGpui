# Proposal

## Why

审计日志的时间标签是按序号差推算的「N 分钟前」，与服务端真实创建时间不一致；导出也不含时间。

## What Changes

- 审计条目保存服务端 `created_at`。
- 日志行显示真实 `MM-DD HH:MM`；本地演示条目回退原有相对时间。
- 审计 CSV 新增时间列。
- 补充导出测试。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：审计真实时间展示与导出。

## Impact

- **客户端**：`data/models.rs`、`data/export.rs`、`net/hydrate.rs`、`ui/server_settings/pages.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
