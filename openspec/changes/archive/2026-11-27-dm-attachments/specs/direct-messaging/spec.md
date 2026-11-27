# Spec Delta

## ADDED Requirements

### Requirement: 私信附件

系统 SHALL 允许私信消息携带附件，正文可以为空；附件 MUST 属于发送者且只能绑定一次。
私信消息序列化 MUST 返回附件列表，形状与频道消息一致。

#### Scenario: 仅附件私信

- **WHEN** 用户向私信发送 `attachment_ids=[file_id]` 且正文为空
- **THEN** 返回 201，`type=attachment`，`attachments` 含该文件

#### Scenario: 附件列表

- **WHEN** 拉取私信消息列表
- **THEN** 每条消息带 `attachments`，图片含 `thumbnail_url`

#### Scenario: 非法附件

- **WHEN** 附件属于其他用户或已绑定到别的消息
- **THEN** 消息仍创建但不包含该附件，不泄露他人文件

### Requirement: 转发到私信保留附件

把频道或私信消息转发到私信时，系统 SHALL 复制来源附件到新的存储 key 并绑定到转发消息，
同时保留来源 payload 中的贴纸 / GIF。

#### Scenario: 频道附件转发到私信

- **WHEN** 转发含 1 个附件的频道消息到私信
- **THEN** 私信返回 `attachments` 含 1 项且 id 与原附件不同，`payload.forward_attachment_count=1`

#### Scenario: 私信来源转发

- **WHEN** 转发一条带附件的私信消息到频道
- **THEN** 新频道消息包含复制后的附件

#### Scenario: 原附件删除

- **WHEN** 来源附件之后被清理
- **THEN** 转发副本仍可访问
