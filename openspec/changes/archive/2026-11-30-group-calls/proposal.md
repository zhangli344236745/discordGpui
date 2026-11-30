# Proposal

## Why

群组私信已有文本/成员/通知，但没有语音或视频通话；群聊只能发消息，无法实时沟通。

## What Changes

- 后端：
  - 新增 `group_calls` 与 `group_call_participants`（迁移 `i9d0e1f2a3b4`）；
  - 接口：
    - `POST /group-dms/{id}/call` 发起或加入（已有 active 则加入）；
    - `POST .../call/join`、`.../call/leave`、`.../call/end`；
    - `GET .../call` 查询 active 通话与参与者；
  - 事件：`GROUP_CALL_START/UPDATE/END` 按成员广播；
  - 房间名 `group-call:{call_id}`，token 走现有 LiveKit 配置。
- 客户端：
  - 群聊标题栏显示通话状态与参与人数；
  - 无通话时显示语音/视频发起按钮；
  - 有通话时可加入、离开、群主/发起人可结束；
  - 连接后复用现有语音引擎，支持麦克风开关；
  - 处理通话开始/更新/结束事件，结束自动断开。

**BREAKING**：无。新表与新增接口。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：群组通话。
- `group-dm`：群语音/视频。

## Impact

- **后端**：模型/迁移、`api/v1/group_dms.py`、events、`tests/test_group_dm.py`。
- **客户端**：DTO/API、app 状态与引擎、chat header。
- **验证**：`pytest`、`ruff`、`cargo test`、client-e2e。
