# Proposal

## Why

健康采样只能事后查看，组件降级时平台管理员不会主动收到通知，恢复也没有记录。

## What Changes

- 新增 `service_incidents` 表记录降级开始/恢复。
- 采样任务在整体状态变化时通知平台管理员。
- 降级期间不重复通知；恢复时通知并计算持续时间。
- SLA 接口返回最近降级事件；支持页展示。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-operations`：SLA 降级通知与事件记录。

## Impact

- **服务端**：`models/misc.py`、`services/health_monitor.py`、`api/v1/system.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`ui/settings/pages.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
