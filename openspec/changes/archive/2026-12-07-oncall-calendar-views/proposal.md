# Proposal

## Why

按日期分组的列表能看未来安排，但无法快速判断一周/一月的覆盖密度与空档。

## What Changes

- 新增轮班日历接口，返回从今天开始的连续日期与每日轮班。
- 客户端值班卡片新增「列表 / 周 / 月」视图切换。
- 周视图展示 7 天，月视图展示 30 天网格，当前班次高亮。
- 空日期显示占位，便于发现无人值班。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：值班日历周/月视图。

## Impact

- **服务端**：`api/v1/servers.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
