# Proposal

## Why

封禁已能在发现页和邀请加入时生效，但被封禁用户没有申诉渠道，管理员也无法在客户端处理误封。

## What Changes

- 新增 `ban_appeals` 表与申诉 API。
- 被封禁用户从发现页加入失败时可直接提交申诉。
- 服务器设置新增「申诉」页，管理员可通过或拒绝。
- 通过申诉自动解除封禁并通知用户；拒绝也通知。
- 防止同一用户对同一服务器重复提交待处理申诉。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：封禁申诉闭环。

## Impact

- **服务端**：`models/misc.py`、`api/v1/appeals.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/chat/appeal_dialog.rs`、`ui/server_settings/*`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
