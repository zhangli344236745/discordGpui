# Design

## Context

附件已有 256KB 分片、进度原子量与取消标志；语音发送此前使用一次性 `upload_attachment`。

## Goals / Non-Goals

**Goals：** 显示真实字节进度；可取消；失败/取消保留录音。

**Non-Goals：** 断点续传、后台发送队列、上传限速。

## Decisions

- **状态**：`VoiceUploadState{sent,total,cancel,done}`，UI 每 200ms 刷新。
- **上传**：`upload_attachment_tracked`；取消标志由服务端分片删除。
- **结果**：成功才删除临时文件；失败/取消恢复 `VoicePreview`。
- **UI**：进度条 + 百分比 + 取消按钮。
- **并发**：同一时间只允许一个语音上传；预览已移出，取消后恢复。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 取消后服务端残留分片 | 上传线程调用 DELETE 清理 |
| 临时文件被删 | 仅成功删除；失败保留 |
| 进度跳动 | 分片 256KB，200ms 刷新 |
