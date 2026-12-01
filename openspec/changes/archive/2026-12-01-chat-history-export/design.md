# Design

## 接口

- `GET /api/v1/channels/{channel_id}/messages/export`
- `GET /api/v1/dms/{dm_id}/messages/export`
- `GET /api/v1/group-dms/{group_id}/messages/export`

统一返回：

```json
{
  "export_version": 1,
  "kind": "channel | dm | group",
  "exported_at": "ISO8601",
  "target": { "id": "...", "name": "..." },
  "message_count": 123,
  "messages": []
}
```

消息结构复用现有列表序列化（频道 `serialize`、私信 `messages_out`、群组 `_messages_out`），确保附件 URL、回应、投票、语音 payload、转发来源与列表一致。

## 权限

- 频道：`VIEW_CHANNEL`，否则 404，避免泄露频道存在性。
- 私信：复用 `dm_service.require_dm`。
- 群组：复用 `_require_group`。

只导出未删除消息，按消息 ID 正序；不做分页，适合当前社区数据规模。

## 客户端

- 标题栏下载图标触发导出，适用于频道、私信与群组。
- 先弹保存对话框，用户取消则不请求。
- 在线：`NetClient::execute` 拉取 JSON，格式化后写盘。
- 离线/演示：用当前已加载消息构造同构快照。
- 文件名 `dgpui-<kind>-<会话名>-<unix秒>.json`，会话名过滤路径分隔符并截断。
- 结果提示条与语音下载提示分离，避免文案串台。

## 取舍

- 不做后台导出任务与压缩包；当前单会话量级可用。
- 附件 URL 为导出时快照，预签名链接可能过期；文件本体不打包。
- 不导出已删除消息与被删除附件。
