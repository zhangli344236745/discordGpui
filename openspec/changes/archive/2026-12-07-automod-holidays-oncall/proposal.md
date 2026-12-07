# Proposal

## Why

工作日/周末时段无法覆盖法定节假日；同时举报只广播给所有管理员，缺少明确的值班联系人，夜间容易无人响应。

## What Changes

- 服务器新增节假日列表（日期 + 名称，最多 90 个）。
- 自动审核规则新增节假日策略：正常、节假日全天生效、节假日停用。
- 服务器新增值班联系人（成员 + 备注）。
- 新举报优先通知值班联系人，并避免与普通审核通知重复。
- 客户端自动审核页新增节假日维护、值班联系人选择与规则节假日策略。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：节假日例外与值班联系人。

## Impact

- **服务端**：`models/guild.py`、`models/moderation.py`、`schemas/*`、`api/v1/moderation.py`、`api/v1/servers.py`、`api/v1/compliance.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`net/hydrate.rs`、`data/models.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
