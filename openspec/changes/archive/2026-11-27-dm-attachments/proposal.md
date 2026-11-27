# Proposal

## Why

私信此前只有正文：客户端可以选附件，但发送时被忽略；转发带附件的频道消息到私信也会丢附件。
审计里「转发附件完整性」因此留下最后一段缺口。

## What Changes

- `POST /dms/{dm_id}/messages` 接受 `attachment_ids`：
  - 正文可为空（仅附件也可发送），附件必须属于发送者且未被占用；
  - 消息 `type=attachment`，附件行绑定到私信消息 id。
- 私信消息序列化（单条与列表）新增 `attachments`，字段形状与频道消息一致
  （`id/filename/mime/size/url`，图片含 `thumbnail_url`）。
- 转发到私信时复制来源附件（频道或私信来源均可），并保留 sticker/gif payload 与
  `forward_attachment_count`。
- 客户端：
  - `DmMessageDto` 解析 `attachments`，私信消息复用现有附件卡片渲染；
  - 私信发送带附件时先上传再调用 `send_dm_message_full`，失败进入统一重试；
  - 私信消息同样解析 payload 中的贴纸/GIF（转发内容可完整呈现）。

**BREAKING**：无。新增可选字段与可选请求字段。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `direct-messaging`：私信附件与转发附件。

## Impact

- **后端**：`schemas/dm.py`、`api/v1/dms.py`、`api/v1/messages.py`、`services/dm.py`、
  `tests/test_dm.py`。
- **客户端**：`net/dto.rs`、`net/api.rs`、`net/hydrate.rs`、`app.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`、`client-e2e`、`openspec validate --strict`。
