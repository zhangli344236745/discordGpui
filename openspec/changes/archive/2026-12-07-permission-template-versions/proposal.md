# Proposal

## Why

即时 JSON 模板无法保存与复用历史配置；服务器调整权限后无法回滚到上一版。

## What Changes

- 新增服务器权限模板版本表。
- 支持保存当前权限快照、列出版本、应用历史版本、删除版本。
- 同名模板自动递增版本号。
- 客户端权限页新增模板名称输入、版本列表与应用/删除。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-administration`：权限模板版本管理。

## Impact

- **服务端**：`models/guild.py`、`api/v1/members.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
