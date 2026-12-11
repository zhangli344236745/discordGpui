# Proposal

## Why

资料卡没有用户 ID，客服与管理员无法快速复制身份用于排查、举报或封禁记录。

## What Changes

- 资料卡新增「复制 ID」入口。
- 用户 ID 从远程成员/人员索引解析。
- 点击复制到剪贴板；无 ID 时不显示。
- 补充中英文文案。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：资料卡复制用户 ID。

## Impact

- **客户端**：`app.rs`、`ui/profile_card.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
