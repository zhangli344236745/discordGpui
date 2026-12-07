# Proposal

## Why

轮班列表按创建顺序滚动，无法直观看到未来几天的覆盖情况，也无法一眼识别当前班次。

## What Changes

- 轮班列表支持 `days` 过滤最近时间窗（1–90 天），按开始时间升序返回。
- 每条轮班返回 `active` 标记。
- 客户端值班卡片改为按日期分组的日历视图，标出当前班次与备注。
- 默认展示未来 30 天。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：值班日历视图。

## Impact

- **服务端**：`api/v1/servers.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
