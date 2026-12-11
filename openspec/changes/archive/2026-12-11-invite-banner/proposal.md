# Proposal

## Why

服务器横幅只在概览与发现页可见；邀请弹层是邀请好友的重要触点，缺少品牌展示。

## What Changes

- 通用 `dialog` 抽出 `dialog_inner`，支持可选横幅。
- 新增 `dialog_with_banner`，保持原 `dialog` 调用不变。
- 邀请弹层在标题下方显示服务器横幅；无横幅不占位。
- 图片加载完成前不显示。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：邀请弹层横幅展示。

## Impact

- **客户端**：`ui/create_dialog.rs`、`ui/invite_dialog.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
