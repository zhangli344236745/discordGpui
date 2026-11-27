# Proposal

## Why

频道有「正在输入」提示，私信没有：`maybe_send_typing` 只在服务器视图触发，服务端也没有私信 typing 接口。
私信是高频会话，这是明显的体验缺口。

## What Changes

- 后端新增 `POST /dms/{dm_id}/typing`：
  - 校验会话成员与屏蔽关系；
  - 向双方用户广播 `TYPING_START`（含 `dm_id`、`user_id`、`name`）。
- 客户端：
  - 私信输入变化时调用私信 typing（仍 3 秒节流）；
  - `TYPING_START` 同时支持 `channel_id` / `dm_id`，只匹配当前会话；
  - 忽略自己的 typing；
  - 私信好友名从事件 `name` 回退（私信对象可能不在成员列表）。

**BREAKING**：无。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `direct-messaging`：私信正在输入。

## Impact

- **后端**：`api/v1/dms.py`、`tests/test_dm.py`。
- **客户端**：`net/api.rs`、`app.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`、client-e2e。
