# Proposal

## Why

群组通话邀请没有服务端超时：离线或未响应的被邀请人既不会收到未接通知，邀请状态也会一直停留在 pending。

## What Changes

- 新增群组邀请超时配置 `GROUP_CALL_INVITE_TIMEOUT_SECONDS`（默认 60 秒）。
- 复用通话 watchdog，超时后：
  - 邀请状态置为 `timeout`；
  - 给被邀请人写入「未接群组通话」通知；
  - 通知正文包含群组名、发起人与语音/视频类型。
- 客户端把 `kind=call` 通知映射为系统通知展示。
- 补充超时邀请的 pytest。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：群组通话邀请超时与未接通知。

## Impact

- **服务端**：`config.py`、`services/calls.py`、`tests/test_group_dm.py`。
- **客户端**：`src/app.rs` 通知类型映射。
- **验证**：`pytest`、`ruff`、`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`、`scripts/voice-e2e.sh`、`openspec validate --all --strict`。
