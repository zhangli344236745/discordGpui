# Proposal

## Why

语音消息已能录制、发送、播放与定位，但缺少两项目常能力：

- 转发语音消息时，服务端只复制音频附件并把类型改成普通转发，接收方看到的是文件附件，失去语音卡片、时长与波形。
- 语音卡片没有下载入口，用户无法把语音保存为本地文件（附件卡片已有下载）。

这与 Discord 的「转发后仍为语音卡片」「可保存语音消息」仍存在差距。

## What Changes

- 频道与私信转发：来源为语音消息时，转发结果保持 `type=voice`，并复制 `duration_ms` / `waveform`，同时保留 `forward_from` 来源提示。
- 客户端离线/演示转发：同步复制 `message.voice`，保证离线链路一致。
- 语音卡片新增下载按钮，消息菜单新增「下载语音」；按消息 ID 生成默认文件名，保存为原始音频（默认 `.ogg`）。
- 下载过程与结果通过消息列表顶部提示条反馈，失败不影响播放。

**BREAKING**：无。转发协议为 additive 兼容；下载仅客户端行为。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-media`：语音消息转发与下载。

## Impact

- **服务端**：`server/app/api/v1/messages.py`，转发时保留语音类型与 payload。
- **客户端**：`app.rs`、`ui/chat/messages.rs`、`ui/chat/message_menu.rs`、`voice/mod.rs`。
- **验证**：pytest、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
