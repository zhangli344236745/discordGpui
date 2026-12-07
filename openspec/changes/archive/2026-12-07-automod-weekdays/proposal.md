# Proposal

## Why

夜间模式通常只在工作日或周末启用；只有每日时段时无法表达「仅工作日 22:00–06:00」这类常见策略。

## What Changes

- 自动审核规则新增 `daily_days`（1=周一 … 7=周日）。
- 不选星期表示每天生效；选择后只有对应星期参与扫描。
- 星期必须配合每日时段填写。
- 客户端新增星期 chips，导出/导入保留配置。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：每日时段按星期筛选。

## Impact

- **服务端**：`schemas/community.py`、`api/v1/moderation.py`、`services/automod.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`net/hydrate.rs`、`data/models.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
