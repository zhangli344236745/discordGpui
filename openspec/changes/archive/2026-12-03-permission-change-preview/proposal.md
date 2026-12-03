# Proposal

## Why

管理员保存频道权限覆盖前看不到会影响哪些成员，容易误操作。需要保存前预览权限变化。

## What Changes

- 新增 `POST /channels/{id}/overrides/preview`：按拟议覆盖计算受影响成员与权限差异。
- 频道权限弹层新增「预览影响」按钮，展示成员名与「允许 → 未授予」等变化。
- 保存成功后清除预览；任何本地状态变化也会使预览失效。
- 预览只读，不修改数据库。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-administration`：频道权限变更预览。

## Impact

- **服务端**：`services/permissions.py`、`api/v1/members.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/chat/channel_permissions.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
