# Proposal

## Why

群组私信已有文本/附件/成员，但消息工具栏被整体隐藏：不能回应、回复、编辑或删除，与 1:1 体验差距明显。

## What Changes

- 后端：
  - `PATCH /group-dms/{g}/messages/{m}` 作者编辑（版本 + edited_at）；
  - `DELETE` 作者或群主软删；
  - `POST/DELETE .../reactions` 回应，新增 `group_dm_reactions` 表；
  - 序列化返回 `reactions`（含 `me`）；
  - 事件：`GROUP_DM_MESSAGE_UPDATE/DELETE`、`MESSAGE_REACTION_ADD/REMOVE` 按成员推送。
- 客户端：
  - 启用群消息工具栏：回应、回复、复制、编辑、删除；
  - 群内隐藏话题/转发/置顶/书签等未支持操作；
  - 回应/编辑/删除按当前群路由到群接口；
  - 群消息 hydrate 解析回应；处理更新/删除/回应事件。

**BREAKING**：无。新增表与接口。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `group-dm`：消息编辑/删除/回应/回复。

## Impact

- **后端**：模型/迁移 `h8c9d0e1f2a3`、`api/v1/group_dms.py`、events、测试。
- **客户端**：DTO/API/hydrate、app、messages、message_menu。
- **验证**：`pytest`、`ruff`、`cargo test`、client-e2e。
