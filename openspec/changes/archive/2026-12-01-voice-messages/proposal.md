# Proposal

## Why

文字与附件之外，Discord 的语音消息能更快表达语气；当前只能实时通话，不能发送短语音。

## What Changes

- 频道、群组消息支持 `voice_duration_ms`；私信使用 `type=voice` + payload。
- 语音消息必须且只能带一个音频附件，服务端保存时长并按语音消息类型返回。
- 客户端输入栏新增麦克风按钮：macOS 用 ffmpeg 录制默认输入，最长 60 秒，再次点击停止并上传发送。
- 消息列表渲染语音卡片：播放按钮与时长，点击下载并播放。
- 录音失败（权限/无声音/过短）给出明确提示。

**BREAKING**：无。新字段与消息类型为 additive。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-media`：语音消息录制、发送与播放。

## Impact

- **后端**：`schemas/message.py`、`messages.py`、`group_dms.py`。
- **客户端**：`voice/record.rs`、DTO/水合、消息模型、输入栏、消息卡片。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e。
