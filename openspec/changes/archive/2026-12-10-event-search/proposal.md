# Proposal

## Why

活动数量增加后，成员需要按标题、描述、频道或发起人快速定位活动；现有筛选只能按状态与个人报名情况。

## What Changes

- 活动面板新增搜索框。
- 搜索匹配标题、描述、频道与发起人，大小写不敏感。
- 搜索与状态/个人筛选叠加生效。
- 无匹配时显示专用空状态。
- 补充中英文占位与空状态文案。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：活动搜索。

## Impact

- **客户端**：`app.rs`、`ui/events_panel.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
