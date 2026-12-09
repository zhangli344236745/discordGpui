# Proposal

## Why

响铃超时的私信通话不会写摘要卡片，聊天里缺少一条「未接听」记录；用户只能看到 CALL_END 事件后失去痕迹。

## What Changes

- 把私信通话摘要生成逻辑从 API 移到 `services/calls.py`，供超时任务复用。
- 响铃超时调用同一摘要函数，写入 `outcome=timeout` 的 call 卡片。
- 超时重复扫描仍由唯一 `client_nonce` 保证只写一条。
- 补充超时摘要的 pytest 断言。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：响铃超时通话摘要。

## Impact

- **服务端**：`services/calls.py`、`api/v1/calls.py`、`tests/test_calls.py`。
- **客户端**：无改动，既有卡片已支持「未接听」。
- **验证**：`pytest`、`ruff`、`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`、`scripts/voice-e2e.sh`、`openspec validate --all --strict`。
