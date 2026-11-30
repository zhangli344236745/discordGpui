# Proposal

## Why

群消息编辑历史只在当前客户端内存中保留：重开应用或换设备后无法查看；其他成员收到更新时历史还会被覆盖。群主虽然服务端可删他人消息，客户端菜单却只对本人展示删除。

## What Changes

- 新增 `group_dm_message_edits` 表，编辑前保存旧正文、编辑者与时间。
- 新增 `GET /group-dms/{id}/messages/{message_id}/edits`，成员可查看编辑历史。
- 群消息 DTO 水合 `edited_at` 为「已编辑」标记；历史按需拉取，避免首屏膨胀。
- 收到 `GROUP_DM_MESSAGE_UPDATE` 时保留本地历史并补入被覆盖的正文，不再清空。
- 群消息菜单按权限展示删除：本人始终可删，群主可删他人；普通成员不显示。

**BREAKING**：无。新表与新接口均为 additive。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `group-dm`：群消息编辑历史持久化与群主删除入口。

## Impact

- **后端**：`models/message.py`、`api/v1/group_dms.py`、Alembic `l1a2b3c4d5e6`。
- **客户端**：`data/models.rs`、`data/persist.rs`、`net/dto.rs`、`net/hydrate.rs`、`net/api.rs`、`app.rs`、`ui/chat/message_menu.rs`。
- **验证**：pytest、ruff、cargo test、client-e2e。
