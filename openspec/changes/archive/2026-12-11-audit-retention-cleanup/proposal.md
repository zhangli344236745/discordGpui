# Proposal

## Why

审计日志只能全部清空；长期运营时无法只清理较早记录，合规与存储管理缺少手段。

## What Changes

- `DELETE /servers/{id}/audit` 新增可选 `older_than_days`（1–365）。
- 指定时只删除该天数之前的日志，并写入一条清理审计。
- 客户端审计页新增「清理 30 天前」。
- 离线演示按 `minutes_ago` 本地清理。
- 补接口测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：审计按时间清理。
- `client-platform`：审计清理入口。

## Impact

- **服务端**：`api/v1/moderation.py`、pytest。
- **客户端**：`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
