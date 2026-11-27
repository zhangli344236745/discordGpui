# Proposal

## Why

接收端已经能渲染多附件，但发送端一次只能选一个文件：`attachment_draft` / `pending_upload` 都是单值。
用户需要分多条消息发送多张图，与 Discord 行为不一致。

## What Changes

- 附件状态改为列表：
  - `attachment_drafts: Vec<Attachment>`（附件条逐个展示）
  - `pending_uploads: Vec<PendingUpload>`（待上传文件）
  - 一次最多 10 个，超出提示并截断。
- `pick_local_attachment` 使用 `pick_files()` 多选；每个文件独立登记元数据。
- 发送时逐个上传，成功后用全部 `file_id` 发一条消息；任一上传失败则整体标记发送失败。
- 失败重试保存整个文件列表，重试时重新上传全部附件后发送。
- 演示附件选择弹层支持点选多个（去重）。
- 切换会话保存草稿时只保留首个附件的展示信息，并清空待上传队列（文件路径不跨会话）。

**BREAKING**：无。消息模型此前已支持 `attachments`。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-media`：发送端多附件上传与重试。

## Impact

- **客户端**：`src/app.rs`、`src/ui/chat/composer.rs`、`src/ui/chat/attachment_picker.rs`。
- **后端**：无改动（`attachment_ids` 已支持列表）。
- **验证**：`cargo test`、`client-e2e`；真机文件对话框多选确认。
