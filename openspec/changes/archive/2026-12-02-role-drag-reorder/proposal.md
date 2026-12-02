# Proposal

## Why

角色层级排序已支持上移/下移按钮，但 Discord 用户习惯直接拖拽角色调整层级。鼠标拖拽能减少多次点击，也让长角色列表的调整更直观。

## What Changes

- 角色行支持拖拽到另一角色行进行排序。
- 拖拽与上移/下移共用同一套顺序提交逻辑，保持乐观更新与失败回滚。
- 拖拽落点采用「插入到目标位置」语义。
- 保留上移/下移按钮作为键盘与无障碍回退。

**BREAKING**：无。仅客户端交互，复用现有 `PUT /servers/{id}/roles/order`。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-administration`：角色拖拽排序。

## Impact

- **客户端**：`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
