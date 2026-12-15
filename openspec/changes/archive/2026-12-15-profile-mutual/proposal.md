# Proposal

## Why

资料卡只展示身份信息；用户看不到与对方共同所在的服务器、共同好友或共同私信，社交上下文不足。

## What Changes

- 客户端接入已有 `GET /users/{id}/mutual`。
- 打开资料卡时按 user_id 拉取共同服务器/好友/私信。
- 共同服务器与共同好友用本地索引映射为名称展示。
- 关闭资料卡或切换到本人时清空。
- 服务端补充接口测试。

## Capabilities

（无新增）

### Modified Capabilities

- `client-social`：资料卡共同关系。

## Impact

- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/profile_card.rs`、`ui/chat/messages.rs`、`ui/member_list.rs`、`i18n.rs`。
- **服务端**：仅补测试（接口已存在）。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
