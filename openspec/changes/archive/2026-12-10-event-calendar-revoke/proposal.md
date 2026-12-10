# Proposal

## Why

活动订阅链接生成后只能在客户端重新生成，管理员缺少撤销入口；链接泄露时无法立即失效。

## What Changes

- 活动面板新增「撤销订阅」按钮。
- 调用既有 `DELETE /servers/{id}/events/feed-token`。
- 成功后提示已撤销；失败提示错误；离线提示无法撤销。
- 补充英文词条与断言。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：活动日历订阅可撤销。

## Impact

- **客户端**：`app.rs`、`ui/events_panel.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
