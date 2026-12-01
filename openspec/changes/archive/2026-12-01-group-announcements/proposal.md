# Proposal

## Why

群组私信已支持消息、通话、成员管理与改名，但缺少 Discord 的群公告：重要信息只能反复发消息，容易被刷走。群公告是 `group-dm` 能力清单中的明确缺口。

## What Changes

- 群组新增公告字段与更新时间/更新人；仅群主可设置或清空。
- 群组摘要、详情与实时 `GROUP_DM_UPDATE` 携带公告，成员即时看到。
- 频道聊天顶部显示群公告横幅，点击打开群组信息。
- 群组信息弹层新增公告编辑框与保存按钮；非群主只读。
- 公告最长 1000 字；空内容表示清空。

**BREAKING**：无。新增列与接口均为 additive。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `group-dm`：群公告。

## Impact

- **服务端**：`models/message.py`、`api/v1/group_dms.py`、Alembic 迁移。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/chat/group_info.rs`、`ui/chat/messages.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
