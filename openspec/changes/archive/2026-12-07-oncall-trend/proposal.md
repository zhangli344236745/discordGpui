# Proposal

## Why

总时长与成员排行只能看累计值，无法判断某段时间是否连续超负荷或存在空档。

## What Changes

- 新增按天聚合的值班时长趋势接口。
- 跨午夜轮班按实际重叠分钟拆分到两天。
- 客户端统计卡片新增每日柱状趋势与日期范围。
- 7/30/90 天切换同时刷新统计与趋势。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：值班时长趋势。

## Impact

- **服务端**：`api/v1/servers.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
