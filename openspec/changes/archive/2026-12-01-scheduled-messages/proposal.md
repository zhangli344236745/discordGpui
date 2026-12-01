# Proposal

## Why

频道、私信与群组已支持实时发送，但无法提前安排公告或提醒。用户只能等到时间点手动发送，容易遗漏；这是基础聊天能力中的明确缺项。

## What Changes

- 新增「定时消息」：用户可为频道、私信或群组创建未来时间的文本消息。
- 服务端定时扫描到期任务，复用现有发送路径投递，确保权限、自动审核、慢速模式与实时广播行为一致。
- 支持查看当前会话的待发送消息并取消。
- 客户端输入框新增定时按钮：选择「10 分钟后 / 1 小时后 / 明天此时 / 3 天后」，并在弹层查看/取消待发送项。
- 发送成功、权限失效、频道删除等情况记录状态；客户端展示待发送列表。

**BREAKING**：无。新增表、接口与客户端入口。

## Capabilities

### New Capabilities

- `scheduled-messages`：定时消息创建、投递与取消。

### Modified Capabilities

（无）

## Impact

- **服务端**：`models/misc.py`、`api/v1/scheduled.py`、`services/scheduled_messages.py`、`main.py`、Alembic 迁移。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`data/schedule.rs`、`ui/chat/composer.rs`、`ui/chat/schedule_dialog.rs`、`ui/chat/mod.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
