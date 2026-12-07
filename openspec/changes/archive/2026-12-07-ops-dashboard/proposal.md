# Proposal

## Why

平台运营缺少统一指标视图，无法快速判断活跃度、增长、公开服务器与举报积压。

## What Changes

- 新增平台运营总览接口 `/admin/overview?days=7|30|90`。
- 返回用户、活跃、消息、服务器、举报、存储与每日趋势。
- 返回消息量 Top 10 服务器。
- 客户端平台管理员新增「运营看板」页。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-operations`：运营数据看板。

## Impact

- **服务端**：`api/v1/admin.py`、`api/v1/__init__.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/settings/*`、`i18n.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
