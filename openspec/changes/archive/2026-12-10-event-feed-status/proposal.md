# Proposal

## Why

活动订阅生成后客户端不知道链接是否仍然有效，管理员重复生成或误撤销时缺少状态依据。

## What Changes

- 服务器新增 `event_feed_created_at`。
- 新增 `GET /servers/{id}/events/feed-token` 返回订阅是否开启与生成时间。
- 生成时记录时间，撤销时清空。
- 客户端打开活动面板时刷新状态；已开启时显示「订阅已开启 · 日期」Chip。
- 生成/撤销后同步刷新状态。
- 新增迁移与状态/权限测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：活动订阅状态查询。
- `client-platform`：活动订阅状态展示。

## Impact

- **服务端**：`models/guild.py`、`api/v1/events.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/events_panel.rs`、`i18n.rs`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
