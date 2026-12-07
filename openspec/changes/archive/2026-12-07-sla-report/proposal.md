# Proposal

## Why

状态页只显示当前组件状态，没有历史可用率、降级次数或每日趋势，无法对外承诺 SLA。

## What Changes

- 后台每 5 分钟采样健康组件并保存 90 天。
- 新增 `/status/sla?days=7|30|90`：
  - 各组件检查次数、可用率、降级次数、最近状态；
  - 每日可用率序列。
- 支持页新增可用率卡片与时间窗切换。
- `/status` 与采样任务共用同一健康组件定义。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-operations`：服务可用率 / SLA 报表。

## Impact

- **服务端**：`models/misc.py`、`services/health.py`、`services/health_monitor.py`、`api/v1/system.py`、`main.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/settings/pages.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
