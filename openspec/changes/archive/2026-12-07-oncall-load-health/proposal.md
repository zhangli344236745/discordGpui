# Proposal

## Why

排班表只能看到谁在值班，无法自动发现未来无人覆盖、单人超负荷或超长班次，容易在事后才暴露问题。

## What Changes

- 新增值班健康检查接口：
  - 未来时间窗覆盖率；
  - 无人值班空档；
  - 单成员负载占比；
  - 超过 12 小时的长班。
- 客户端统计卡片展示覆盖率与预警列表。
- 有兜底值班人时视为全程覆盖。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：值班负载预警。

## Impact

- **服务端**：`api/v1/servers.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
