# Proposal

## Why

活动多起来后，成员需要快速找到自己报名的活动和已签到的活动；现有筛选只有时间状态。

## What Changes

- 活动面板新增「我报名的」与「我签到的」筛选。
- 筛选与时间状态筛选互斥，计数实时计算。
- 筛选标签接入 i18n，英文界面不再显示中文状态。
- 离线演示数据同样支持。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：活动个人筛选。

## Impact

- **客户端**：`app.rs`、`ui/events_panel.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
