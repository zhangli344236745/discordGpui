# Proposal

## Why

多附件发送只有「待发送」状态：大文件上传期间没有百分比、不能取消；用户只能等待或强退。
计划中的「上传进度与取消」因此推进。

## What Changes

- 后台上传改为分片：
  - `PATCH /uploads/{id}/content?offset=N` 追加 256KB 分片；
  - `POST /uploads/{id}/complete` 校验完整大小、MIME 并生成缩略图；
  - `DELETE /uploads/{id}` 取消并清理分片；
  - 新增 `attachments.received_bytes`（迁移 `f6a7b8c9d0e1`），offset=0 可重置重传；
  - 分片落 `upload_dir/.partial/{id}.part`，完成时才写入最终存储（兼容 S3）。
- 客户端网络线程：
  - `upload_attachment_tracked` 按 256KB 分片发送，实时写入 `AtomicU64` 已发送字节；
  - 每片之间检查 `AtomicBool` 取消标记，取消时调用 DELETE 并返回错误。
- 客户端界面：
  - 发送时在输入区上方展示每个附件的进度条、百分比与「取消」；
  - 200ms ticker 重绘，上传结束/失败后自动收起；失败消息仍可整体重试。

**BREAKING**：无。原整包 `PUT` 保留；新字段默认 0。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-media`：分片上传、进度与取消。

## Impact

- **后端**：`api/v1/uploads.py`、`models/message.py`、迁移、`tests/test_media.py`。
- **客户端**：`net/worker.rs`、`app.rs`、`ui/chat/composer.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`、client-e2e、分片 API 实测。
