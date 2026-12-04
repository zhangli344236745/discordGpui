# Proposal

## Why

绝对时间窗口只能覆盖一次性活动；夜间守护、周末模式等场景需要每天重复的时段规则。

## What Changes

- 自动审核规则新增 `daily_from` / `daily_until`（UTC `HH:MM`）。
- 支持跨午夜时段（如 22:00–06:00）。
- 与绝对生效窗口同时存在时必须两者都满足。
- 每日时段必须成对填写，开始与结束不能相同。
- 客户端新增每日时段输入与保存，导出/导入保留配置。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：自动审核每日重复时段。

## Impact

- **服务端**：`schemas/community.py`、`api/v1/moderation.py`、`services/automod.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`net/hydrate.rs`、`data/models.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
