# Design

## 数据

`group_dms` 新增：

- `announcement TEXT NOT NULL DEFAULT ''`
- `announcement_by VARCHAR(24) NULL`
- `announcement_updated_at TIMESTAMP NULL`

清空公告时同时清空更新人与时间。

## 接口

`PATCH /api/v1/group-dms/{group_id}/announcement`

```json
{ "text": "本周六 20:00 语音活动" }
```

- 仅群主可调用；非群主按 404 处理，避免泄露群公告接口。
- 文本 `strip()` 后保存，最长 1000 字。
- 成功后向所有成员推送 `GROUP_DM_UPDATE`，payload 为成员视角的群组摘要。
- `GET /group-dms/{id}` 与列表摘要新增 `announcement`、`announcement_by`、`announcement_updated_at`。

## 客户端

- `GroupDmDto` 增加三个字段，旧服务端缺字段时默认为空。
- 群组聊天顶部显示公告横幅：喇叭图标、`群公告` 标签、正文；点击打开群组信息。
- 群组信息弹层：
  - 群主：公告输入框 + 「保存公告」；清空输入并保存即删除公告。
  - 非群主：只读展示公告正文。
- 保存成功用现有 `group_info_notice` 反馈，并依赖 `GROUP_DM_UPDATE` 同步横幅。

## 取舍

- 不做公告历史版本与富文本，保持单条纯文本。
- 不新增独立权限位；当前群组只有群主管理模型，直接复用。
- 横幅不做关闭记忆，公告存在即常驻。
