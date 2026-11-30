# Proposal

## Why

群组私信没有通知：成员离开客户端后收不到提醒；客户端未读只靠本地 +1，可能与服务端不一致。
本轮补齐群通知与精确未读。

## What Changes

- 后端：
  - 群消息发送时为其他成员创建通知（kind=dm，target_kind=group，target_id=群 id）；
  - 新增 `GET /group-dms/{id}` 单群摘要（精确未读）。
- 客户端：
  - 通知目标新增 Group，点击直接打开群聊；
  - 收到非当前群消息时不再本地 +1，而是拉取单群摘要校准未读与最近消息；
  - 打开群时调用 read 清零。
- 服务端测试覆盖通知内容与摘要未读。

**BREAKING**：无。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `group-dm`：通知与未读校准。
- `search-and-notifications`：群组通知目标。

## Impact

- **后端**：`api/v1/group_dms.py`、`services/notifications.py`、`tests/test_group_dm.py`。
- **客户端**：`data/models.rs`、`net/api.rs`、`app.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`、client-e2e。
