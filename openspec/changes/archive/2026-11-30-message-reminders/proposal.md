# Proposal

## Why

用户看到重要消息后需要稍后回看，但现有书签只做收藏，没有定时提醒；Discord 的 Remind Me 能按时间把消息重新带回通知中心。

## What Changes

- 新增消息提醒表与 API：创建、列出（按消息过滤）、取消。
- 支持频道、私信、群组私信三类消息，创建时校验可见性并保存标题/摘要快照。
- 后台每 10 秒扫描到期提醒，通过通知中心与 `NOTIFICATION_CREATE` 投递，幂等标记已发送。
- 客户端消息菜单新增「提醒我」，浮层提供 10 分钟 / 1 小时 / 明天，并列出/取消该消息的待处理提醒。
- 通知中心新增「提醒」类型；点击跳转到对应频道、私信或群组。

**BREAKING**：无。新表与新接口为 additive。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `search-and-notifications`：消息定时提醒。

## Impact

- **后端**：`models/misc.py`、`services/reminders.py`、`api/v1/reminders.py`、`main.py`、Alembic `p1f2a3b4c5d6`。
- **客户端**：DTO/API、消息菜单、提醒浮层、通知类型与跳转。
- **验证**：pytest、ruff、cargo test、client-e2e。
