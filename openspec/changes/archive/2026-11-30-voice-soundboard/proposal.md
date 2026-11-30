# Proposal

## Why

语音频道只能说话/共享，缺少 Discord 的音板：成员无法用短音效活跃气氛；设置页也没有音效管理入口。

## What Changes

- 每个服务器可管理音板音效（名称 + 音频附件，≤2MB），上传/删除需要 `MANAGE_CHANNELS`，成员可查看。
- 音效元数据落库，文件复用附件存储与 `/media` 地址。
- 客户端服务器设置新增「音板」页：上传音频、列出大小、删除。
- 语音房间新增音板按钮与音效网格；点击后本地立即播放，并通过 LiveKit 数据通道 `soundboard` topic 广播给房间。
- 远端收到数据包后本地播放并显示提示；非 macOS 平台不播放音频但不影响其他端。

**BREAKING**：无。新表、新接口与新数据通道均为 additive。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：服务器音板与房间广播。

## Impact

- **后端**：`models/misc.py`、`api/v1/soundboard.py`、Alembic `q1b2c3d4e5f6`。
- **客户端**：DTO/API、设置页、语音房间、LiveKit 数据通道、音频播放。
- **验证**：pytest、ruff、cargo test（含 voice-livekit）、client-e2e。
