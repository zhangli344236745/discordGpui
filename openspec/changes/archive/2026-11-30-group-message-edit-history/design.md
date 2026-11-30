# Design

## Context

频道消息已有 `message_edits` 表与 `/messages/{id}/edits`；群消息只有 `edited_at` 与 `version`，编辑历史由客户端临时保存。桌面快照会持久化 `Message.edit_history`，但服务端无来源。

## Goals / Non-Goals

**Goals：** 编辑历史跨会话/设备一致；编辑标记可靠；群主删除入口可见。

**Non-Goals：** 历史回滚、编辑差异高亮、历史分页（单条消息版本通常很少）、频道编辑历史接口迁移。

## Decisions

- **模型**：`group_dm_message_edits(id, message_id, content, edited_by, created_at)`，删除消息级联删除历史。
- **写入**：编辑且正文变化时先插入旧正文，再更新消息与 `edited_at`、`version`。
- **读取**：成员可读；按 id 倒序返回（最新在前），客户端反转为旧→新填充浮层。
- **水合**：新增 `Message.edited`，由 `edited_at.is_some()` 设置；`is_edited()` 兼容本地历史，避免仅靠历史非空判断。
- **事件合并**：收到他人/自己的更新时，保留已有历史，若正文变化且历史中无旧文，则补一条「编辑前」。
- **按需拉取**：打开编辑历史时异步请求服务端，回填到对应群消息；失败保留本地历史。
- **删除入口**：新增 `can_delete_message(index)`：本人或非群组返回 true；群组仅群主可删他人。仅控制菜单可见性，权限仍由服务端校验。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 历史请求与浮层关闭竞态 | 回填按 group_id/message_id 定位，不影响已关闭浮层 |
| 事件重复补历史 | 补入前检查历史中是否已有同一正文 |
| 旧快照无 `edited` 字段 | `serde(default)` 兼容，本地历史仍可判定 |
| 频道删除菜单语义 | 仅群组收紧，频道继续由服务端 `MANAGE_MESSAGES` 校验 |
