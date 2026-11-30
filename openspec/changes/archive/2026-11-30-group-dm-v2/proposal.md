# Proposal

## Why

群组私信 v1 只支持固定成员与文本消息；产品需要成员管理（改名、加人、移除/退出）与附件，
这是 v2 的重点。

## What Changes

- 后端：
  - `PATCH /group-dms/{id}` 改名（群主）；
  - `POST /group-dms/{id}/members` 加人（成员均可，总人数 ≤10）；
  - `DELETE /group-dms/{id}/members/{user_id}` 移除成员 / 自己退出；群主退出时转移给最早成员；
  - `GROUP_DM_UPDATE` 按成员生成各自摘要推送；被移除者收到 `GROUP_DM_REMOVE`；
  - 群消息支持 `attachment_ids`，序列化返回 `attachments`，类型为 `attachment`。
- 客户端：
  - 群聊标题栏新增成员信息入口；
  - 群组信息弹层：群主改名、成员列表、移除/退出、从好友中添加；
  - 群消息支持附件上传发送与附件卡渲染；
  - 处理 `GROUP_DM_UPDATE` / `GROUP_DM_REMOVE` 事件。

**BREAKING**：无。新增可选字段与接口。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `group-dm`：成员管理与附件。
- `direct-messaging`：群组信息与事件。

## Impact

- **后端**：`api/v1/group_dms.py`、events、`tests/test_group_dm.py`。
- **客户端**：DTO/API/hydrate、app、`ui/chat/group_info.rs`、header、send 流程。
- **验证**：`pytest`、`ruff`、`cargo test`、client-e2e。
