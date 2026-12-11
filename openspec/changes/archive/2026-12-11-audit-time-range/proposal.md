# Proposal

## Why

审计日志只能按类别与关键词筛选，无法只看近期操作；管理员排查近期事件时需要手动浏览。

## What Changes

- 审计接口新增 `minutes_ago`。
- 客户端审计页新增「24 小时 / 7 天 / 30 天」时间筛选。
- 时间筛选与类别、搜索叠加；CSV 导出跟随结果。
- 新增接口字段测试与 i18n。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：审计条目相对时间。
- `client-platform`：审计时间范围筛选。

## Impact

- **服务端**：`api/v1/moderation.py`、pytest。
- **客户端**：`net/dto.rs`、`net/hydrate.rs`、`data/models.rs`、`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
