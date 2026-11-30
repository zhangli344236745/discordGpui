# Proposal

## Why

私信目前只有 1:1；产品需要多人私信（群组 DM）。完整模型改造较大，本变更先交付可用的 v1：
创建、列表、文本消息、未读、正在输入与历史分页；附件/贴纸/通话/成员管理留到后续。

## What Changes

- 后端新增三张表：
  - `group_dms`（名称、owner）；
  - `group_dm_members`（成员、加入时间、最后已读消息）；
  - `group_dm_messages`（文本消息、幂等 nonce、软删/编辑字段）。
- 接口：
  - `POST /group-dms` 创建（1–9 位成员，总人数 ≤10，名称可空自动生成）；
  - `GET /group-dms` 列表（成员、未读数、最近消息/时间）；
  - `GET /group-dms/{id}/messages`（before/limit/has_more）；
  - `POST /group-dms/{id}/messages`（content + client_nonce 幂等 + 限流）；
  - `POST /group-dms/{id}/read`、`POST /group-dms/{id}/typing`。
- 事件：`GROUP_DM_CREATE`、`GROUP_DM_MESSAGE_CREATE`、`TYPING_START(group_id)` 按成员 user scope 推送。
- 客户端：
  - 私信侧栏新增「群组私信」区与「创建群组私信」入口（选择好友 + 名称）；
  - 群组聊天复用现有消息列表/输入框；发送文本、历史分页、未读清零；
  - 群组视图标题显示成员数，隐藏 1:1 通话按钮；
  - 私信输入 typing 支持群组作用域。

**BREAKING**：无。新表与新增接口。

## Capabilities

### New Capabilities

- `group-dm`：多人私信的创建、消息与已读。

### Modified Capabilities

- `direct-messaging`：侧栏与视图支持群组。

## Impact

- **后端**：模型/迁移、`api/v1/group_dms.py`、events、`tests/test_group_dm.py`。
- **客户端**：DTO/API、hydrate、app 状态与事件、DM 侧栏、群组创建弹层、chat header。
- **验证**：`pytest`、`ruff`、`cargo test`、client-e2e。
