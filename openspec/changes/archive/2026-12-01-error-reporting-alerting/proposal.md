# Proposal

## Why

有 metrics 与 JSON 日志，但未处理异常没有聚合，也没有自动告警；线上 500 只能靠用户反馈或人工翻日志发现。

## What Changes

- 新增 `error_events` 表，未处理异常按 `kind + path + message` 指纹聚合次数与首末时间。
- 保留最近 `ERROR_EVENT_LIMIT` 条，避免无限增长。
- 新增受 `OPS_TOKEN` 保护的 `GET /api/v1/ops/errors`，返回最近 50 条聚合错误。
- 配置 `ALERT_WEBHOOK_URL` 后，按指纹冷却推送 Slack 兼容 JSON 告警；失败不影响原请求。
- 错误记录包含 request_id 与 trace_id，便于串联日志。

**BREAKING**：无。新表、新接口与可选配置均为 additive。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-operations`：错误聚合与告警。

## Impact

- **后端**：`models/misc.py`、`services/error_reporting.py`、`main.py`、`system.py`、Alembic `u1f2a3b4c5d6`。
- **验证**：pytest、ruff。
