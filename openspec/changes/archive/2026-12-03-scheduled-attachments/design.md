# Design

## 数据

`scheduled_messages` 新增 `attachment_ids JSON NULL`，保存待发送附件 ID 列表。

## 创建

- 请求新增 `attachment_ids`，最多 10 个。
- 内容或附件至少一个。
- 校验附件属于当前用户且 `message_id IS NULL`。
- 返回 `attachment_ids`。

## 投递

复用现有发送路径：

- 频道 `MessageCreate(attachment_ids=...)`
- 私信 `DmMessageCreate(attachment_ids=...)`
- 群组 `GroupMessageCreate(attachment_ids=...)`

发送函数负责绑定附件到新消息，保持附件校验与消息广播一致。

## 客户端

- 创建定时消息时若存在待上传附件，先逐个 `upload_attachment`，成功后再创建。
- 附件上传失败保留草稿并提示。
- 创建成功后清理待上传附件与附件草稿。
- 定时弹层预览显示附件数量。
