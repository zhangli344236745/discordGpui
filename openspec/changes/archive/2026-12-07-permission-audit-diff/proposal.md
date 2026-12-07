# Proposal

## Why

审核日志只记录「更新了权限矩阵」，看不到具体哪个角色、哪项权限从什么状态变成什么状态，事后追责与复盘困难。

## What Changes

- 新增权限差异表，记录服务器权限矩阵与频道覆盖的结构化前后值。
- 新增权限差异接口与 CSV 导出。
- 客户端审核日志页新增「权限差异」卡片与导出按钮。
- 单频道、批量频道与服务器矩阵变更均记录。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-administration`：权限审计差异报告。

## Impact

- **服务端**：`models/guild.py`、`api/v1/members.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
