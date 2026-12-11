# Proposal

## Why

资料卡展示角色与状态，但没有成员加入服务器的时长；管理员和成员缺少上下文。

## What Changes

- 资料卡新增加入时长行，使用成员真实 `joined_minutes`。
- 加入时长文案支持中英文。
- 非成员/好友资料不显示该行。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：资料卡加入时间。

## Impact

- **客户端**：`app.rs`、`data/models.rs`、`ui/profile_card.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
