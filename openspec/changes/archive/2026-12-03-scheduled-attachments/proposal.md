# Proposal

## Why

定时消息目前只支持文本。社区公告常带海报或说明文件，用户只能先手动上传再等待发送。

## What Changes

- 定时消息支持 0–10 个附件。
- 客户端选择附件后创建定时消息时，先上传附件，再把附件 ID 一并创建。
- 服务端存储附件 ID，到点投递时复用现有发送路径绑定附件。
- 创建时校验附件属于作者且未发送。

**BREAKING**：无。新增字段与迁移。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `scheduled-messages`：定时消息附件。

## Impact

- **服务端**：`models/misc.py`、`api/v1/scheduled.py`、`services/scheduled_messages.py`、Alembic 迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/chat/schedule_dialog.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
