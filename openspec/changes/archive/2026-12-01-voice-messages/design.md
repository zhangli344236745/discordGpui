# Design

## Context

消息已有附件上传与 `msg_type/payload`；客户端音频播放已有 `sound::play_remote`；macOS 自带 ffmpeg 可用。

## Goals / Non-Goals

**Goals：** 频道/群组/私信可发送语音；可播放；失败可解释。

**Non-Goals：** 波形图、拖动进度、转写、噪音处理、非 macOS 录制、断点续录。

## Decisions

- **协议**：频道/群组新增 `voice_duration_ms`，服务端设置 `msg_type=voice` 与 payload；私信沿用 `type=voice`。
- **校验**：必须恰好一个附件；时长 0–600000ms。
- **录制**：`ffmpeg -f avfoundation -i :0 -t 60 -c:a aac` 写临时 m4a；停止时按实际时长上传。
- **发送**：上传附件后调用频道/群组/私信语音接口；成功后把返回消息水合并合并到列表。
- **渲染**：`Message.voice {url,duration_ms}`，卡片点击调用 `play_remote`。
- **持久化**：语音字段随消息快照保存，旧数据缺省 None。
- **平台**：非 macOS 返回不支持提示，不崩溃。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 麦克风权限 | ffmpeg 空文件/退出时提示检查权限 |
| 临时文件 | 上传后立即删除 |
| 无 ffmpeg | 启动失败提示 |
| 事件回显重复 | 使用 nonce 与 merge_message |
