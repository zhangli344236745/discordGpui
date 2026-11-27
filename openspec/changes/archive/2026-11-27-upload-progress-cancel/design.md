# Design

## Context

附件上传当前是一次性 `PUT` 整个文件：网络线程只有成功/失败，UI 只有「待发送」。
对象存储接口只有 `save/read/delete`，不支持追加写。

## Goals / Non-Goals

**Goals：** 大文件可显示真实字节进度、可取消；断点/重试简单可靠；S3 与本地一致。

**Non-Goals：** 真正断点续传（重试从 0 开始）、并行分片、上传限速、S3 multipart 直传。

## Decisions

- **分片落临时文件**：`.partial/{file_id}.part` 追加写；完成时一次性 `storage.save`，
  因此 S3 依旧只调用一次写入，不需要 multipart 实现。取消/完成删除分片。
- **offset 语义**：必须等于服务端 `received_bytes`；`offset=0` 时截断重置，
  使重试无需额外协商；超出声明大小返回 413。
- **complete 校验**：`received_bytes == size` 才合并；再走 `media.verify_claimed` 与缩略图。
- **取消**：`DELETE /uploads/{id}` 删除分片与未完成记录；已完成返回 409。
- **客户端进度**：每个文件一个 `AtomicU64`，网络线程每片后写入；UI 200ms ticker 读取并重绘，
  不经过数百次跨线程消息。
- **取消标记**：每个文件一个 `AtomicBool`，按钮置位；网络线程在分片边界检查，
  调用 DELETE 后返回「已取消上传」。
- **兼容**：旧整包 PUT 保留并把 `received_bytes=size`；旧客户端不受影响。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 分片与整包混用 | complete 前不可见；两种方式都要求最终大小一致 |
| 临时文件残留 | 完成/取消删除；启动清理可后续补 |
| 并发同 id 写入 | 上传任务属于单用户，offset 校验拒绝乱序 |
| ticker 空转 | jobs 清空后立即停止 |
| 取消后消息失败 | 保留待重试文件列表，重试重新从 0 上传 |
