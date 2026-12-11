# Proposal

## Why

资料卡角色只是展示，管理员查看某角色成员仍需手动进入服务器设置并筛选；缺少从资料卡直接钻取。

## What Changes

- 点击资料卡角色 Chip 打开服务器设置成员页。
- 自动应用该角色筛选。
- 关闭资料卡并切换到服务器视图。
- 保留现有成员搜索/排序/导出。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：资料卡角色钻取成员。

## Impact

- **客户端**：`app.rs`、`ui/profile_card.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
