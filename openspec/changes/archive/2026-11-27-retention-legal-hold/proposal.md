# Proposal

## Why

服务端已实现保留策略与法务持有（含清理任务和删除保护），客户端没有管理入口，
商用合规能力只完成了一半。

## What Changes

- 服务器设置新增「保留与法务」页（需要 `MANAGE_SERVER`）：
  - 消息/附件/审计日志保留天数，按 30 天步进调整并保存；
  - 0 表示不自动清理；
  - 法务持有列表与新增（消息/频道/用户 + 目标 id + 备注）、解除。
- 进入页面时同时加载保留策略与持有列表；失败显示原因（含无权限）。

**BREAKING**：无。复用已有接口。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-moderation`：保留策略与法务持有管理。

## Impact

- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/*`。
- **后端**：无改动（已有接口与清理测试）。
- **验证**：`pytest tests/test_compliance.py`、`cargo test`、client-e2e。
