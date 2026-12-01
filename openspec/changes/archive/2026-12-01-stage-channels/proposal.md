# Proposal

## Why

Discord 的 Stage 频道用于发布会、分享会和问答：只有发言者能开麦，听众默认静音并可申请上麦。当前只有普通语音频道，缺少主持人与听众秩序。

## What Changes

- 新增频道类型 `stage`，创建频道时可选择文字/语音/论坛/Stage。
- 新增 Stage 活动：主题、进行中/结束、发言者、听众、上麦申请。
- 成员可加入听众、申请发言；主持人可允许发言或降为听众；发起人/管理员可结束。
- Stage 与语音房间复用 LiveKit；听众加入时客户端自动闭麦，成为发言者后自动开麦。
- `STAGE_UPDATE` 广播活动状态；客户端 Stage 页展示主题、发言者、申请与听众。
- 服务端允许 `stage` 频道加入语音房间。

**BREAKING**：无。新频道类型与接口为 additive。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：Stage 频道与发言者管理。

## Impact

- **后端**：`models/misc.py`、`api/v1/stage.py`、`voice.py`、`events.py`、Alembic `x1c2d3e4f5a6`。
- **客户端**：ChannelKind、创建频道、Stage DTO/API/页面、事件处理、语音加入。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e。
