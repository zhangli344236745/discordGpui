# Design

## Context

附件上传已支持任意 MIME 并校验大小，存储层提供 URL；语音引擎已有命令/事件通道，LiveKit Rust SDK 支持 reliable data packet。客户端提示音通过 `afplay` 播放。

## Goals / Non-Goals

**Goals：** 服务器级音效管理；房间内一键播放；远端同步播放；权限与配额可控。

**Non-Goals：** 播放混音音量控制、音效收藏/最近使用、审核队列、跨平台音频后端、5 秒时长解析。

## Decisions

- **模型**：`soundboard_sounds(server_id, name, attachment_id, uploader_id)`，`(server_id,name)` 唯一；删除时级联删除附件与存储文件。
- **校验**：MIME 必须 `audio/*`，大小 ≤2MB；上传附件必须属于当前用户且已完成。
- **接口**：`GET/POST/DELETE /servers/{id}/soundboard`；写操作要求 `MANAGE_CHANNELS`，读要求服务器成员。
- **广播**：`VoiceCommand::PlaySoundboard` 发布 `DataPacket{topic:"soundboard", payload:{name,url}, reliable:true}`。
- **播放**：本端点击后立即下载并播放；远端 `DataReceived` 转成 `VoiceEvent::Soundboard`，UI 播放并提示。
- **UI**：设置页管理；语音房间音板按钮展开网格，空列表给出上传指引。
- **平台**：macOS 用 `afplay` 下载临时文件播放；其他平台为空操作。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 数据通道被滥用 | 仅音频 URL + 名称，无任意命令执行 |
| 音频过大 | 2MB 上限；客户端上传前不解析时长 |
| 多端同时播放 | 各自本地混音，符合 Discord 行为 |
| 临时文件残留 | 播放结束删除；下载失败不落盘 |
| 非 macOS | 空操作，不影响房间其他成员 |
