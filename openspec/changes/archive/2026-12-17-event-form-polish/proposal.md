# Proposal

## Why

活动创建/编辑表单没有取消入口，误操作只能关闭整个日程面板；活动删除按钮点击即执行且无确认，非发起人删除时也只看到笼统权限错误。

## What Changes

- 创建/编辑表单底部新增「取消」按钮：关闭表单、清空草稿并退出编辑状态。
- 活动删除改为两步确认：点击删除按钮先展开卡片内确认条（删除/取消），确认后才调用删除或本地移除。
- 关闭日程面板、切换会话或清理状态时同时收起删除确认与编辑状态。
- 在线删除返回 403 时提示「只有活动发起人或管理员可以删除活动」；失败时清理确认态。
- 补充 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-growth`：活动表单取消、删除确认与删除权限提示。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/events_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
