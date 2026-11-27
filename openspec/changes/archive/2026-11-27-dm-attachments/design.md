# Design

## Context

附件行 `attachments.message_id` 是普通字符串（无外键），既被频道消息使用，也可被私信消息复用。
私信序列化此前不查附件表，客户端 `DmMessageDto` 也没有 `attachments` 字段。

## Goals / Non-Goals

**Goals：** 私信可发送附件与图片、转发到私信保留附件、私信消息跨端一致。

**Non-Goals：** 私信附件配额策略独立化（沿用 `/uploads` 现有配额）、多附件 UI 改造（客户端仍展示首个附件）、
私信贴纸/GIF 选择器（本轮只解析转发 payload）。

## Decisions

- **复用附件表**：`attachments.message_id` 直接存私信消息 id。频道与私信 id 都是 24 位随机串，
  不会冲突；删除私信软删时文件保留，符合现有附件语义。
- **请求语义**：`attachment_ids` 与正文至少一个非空；`type` 显式为 `attachment`，便于客户端区分。
  附件必须满足 `owner_id == 当前用户` 且 `message_id IS NULL`，否则跳过（与频道发送一致）。
- **序列化**：`dm_service.attachments_by_message` 批量查附件，单条 `message_out` 与列表
  `messages_out` 共用；URL 仍由 `storage.url_for` 生成，S3 预签名同样生效。
- **转发**：来源统一取 `channel_message.id` 或 `dm_message.id`，复用频道转发的 `_copy_forward_attachments`；
  `dm_payload` 复制 sticker/gif 并写入 `forward_attachment_count`。
- **客户端**：`dm_message_from` 与频道 `message_from` 共用 `apply_attachment` / `apply_payload_media`，
  保证同一套卡片渲染；私信发送复用上传流程与 `failed_uploads` 重试。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 附件 id 归属校验遗漏 | 只接受当前用户且未绑定的附件，其余忽略 |
| 私信删除后文件泄漏 | 与频道一致，文件由清理策略回收 |
| 旧客户端不识别 attachments | 字段可选，旧客户端按正文渲染 |
| 客户端只展示首个附件 | 与频道现状一致，后续统一改造 |
