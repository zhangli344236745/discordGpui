# Proposal

## Why

临时活动、夜间守护或迁移期间需要规则只在指定时间生效；目前只能手工启用/停用，容易忘记恢复。

## What Changes

- 自动审核规则新增 `active_from` 与 `active_until`（ISO 8601）。
- 当前时间不在窗口内时跳过该规则；留空表示长期生效。
- 创建/更新/导入校验时间格式，并要求生效时间早于结束时间。
- 客户端自动审核页新增定时窗口输入与保存按钮。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：自动审核定时生效。

## Impact

- **服务端**：`schemas/community.py`、`api/v1/moderation.py`、`services/automod.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`net/hydrate.rs`、`data/models.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
