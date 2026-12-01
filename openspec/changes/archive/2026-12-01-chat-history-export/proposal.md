# Proposal

## Why

消息工具已具备书签、置顶、搜索与通知，但用户无法把会话记录导出留存或迁移。Discord 与主流社区产品都提供数据导出能力，这是当前「消息导出」差距中的明确缺项。

## What Changes

- 服务端新增频道、私信、群组私信聊天记录导出接口，返回完整消息 JSON（含附件、回应、投票、语音元数据）。
- 导出遵循现有会话权限：频道需要 `VIEW_CHANNEL`，私信/群组需为成员。
- 客户端标题栏新增导出按钮：选择保存位置后拉取并写入 JSON。
- 离线/演示模式导出当前已加载的消息快照，保证基本可用。
- 导出中、成功、失败通过消息列表顶部提示条反馈；默认文件名包含会话类型、名称与时间戳。

**BREAKING**：无。仅新增只读接口与客户端按钮。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `content-tools`：聊天记录导出。

## Impact

- **服务端**：`messages.py`、`dms.py`、`group_dms.py`。
- **客户端**：`app.rs`、`net/api.rs`、`data/export.rs`、`ui/chat/header.rs`、`ui/chat/messages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
