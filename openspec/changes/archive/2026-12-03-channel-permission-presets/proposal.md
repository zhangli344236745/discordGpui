# Proposal

## Why

频道权限向导已支持逐项设置，但管理员仍需为每个角色手动点六项。常见场景（只读频道、禁止发言、开放讨论、私密频道）可以一键套用模板，减少重复操作与配置错误。

## What Changes

- 频道权限弹层新增「快速模板」：
  - 只读
  - 禁止发言
  - 开放讨论
  - 私密频道
- 点击模板只修改当前选中角色的本地状态，仍需点「保存」才提交，避免误操作。
- 模板映射集中为纯函数并带单测。

**BREAKING**：无。仅客户端交互。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-administration`：频道权限预设模板。

## Impact

- **客户端**：`data/models.rs`、`app.rs`、`ui/chat/channel_permissions.rs`。
- **验证**：cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
