# Proposal

## Why

响铃超时后只写了通话摘要，被叫方没有显式「未接来电」通知；摘要卡片里的参与者也是纯文本，无法快速查看资料。

## What Changes

- 响铃超时时给被叫方写入 `call` 类型通知：
  - 标题「未接来电」；
  - 正文包含主叫与语音/视频类型。
- 通知通过 `NOTIFICATION_CREATE` 实时推送，并随通知中心持久化。
- 通话摘要卡片的参与者名称改为可点击，打开用户资料卡。
- 保持摘要卡片「未接听」展示不变。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：未接来电通知与摘要参与者交互。

## Impact

- **服务端**：`services/calls.py`、`tests/test_calls.py`。
- **客户端**：`src/ui/chat/messages.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`、`scripts/voice-e2e.sh`、`openspec validate --all --strict`。
