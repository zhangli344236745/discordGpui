# Proposal

## Why

公开服务器只要勾选 `is_public` 就立即出现在发现页，缺少简介质量与内容审核，容易被空壳、违规社区占据目录。

## What Changes

- 服务器新增发现页审核状态：draft/pending/approved/rejected。
- 所有者提交审核，平台管理员通过或拒绝；拒绝必须填写原因。
- 发现页只展示已通过服务器。
- 客户端服务器概览新增上架状态、提交与撤回；平台管理员新增「服务器审核」页。
- 旧有公开服务器迁移时标记为已通过，避免目录清空。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-growth`：发现页服务器审核。

## Impact

- **服务端**：`models/guild.py`、`schemas/guild.py`、`api/v1/servers.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/hydrate.rs`、`net/api.rs`、`app.rs`、`ui/settings/*`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
