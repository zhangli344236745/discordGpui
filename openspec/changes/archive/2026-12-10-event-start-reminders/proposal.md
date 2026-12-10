# Proposal

## Why

服务器日程已支持报名，但活动开始前没有提醒；成员容易错过已报名的活动，管理员也缺少提升到场率的手段。

## What Changes

- 报名记录新增提醒设置：
  - `reminder_minutes`：15 分钟 / 1 小时 / 关闭（0）；
  - `reminded_at`：幂等投递标记。
- `PUT /events/{id}/rsvp` 支持可选 `reminder_minutes`；活动输出新增 `reminder_minutes`。
- 新增后台扫描：在提醒窗口内为已报名成员创建通知，活动开始或结束后不再重复投递。
- 修改活动开始时间时重置该活动的提醒标记。
- 客户端活动卡片在已报名且未开始时显示提醒档位 Chip。
- 新增迁移与接口/投递测试。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：活动报名支持开始提醒。
- `social-graph`：活动提醒与通知投递。

## Impact

- **服务端**：`models/community.py`、`api/v1/events.py`、`services/event_reminders.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`net/hydrate.rs`、`data/models.rs`、`app.rs`、`ui/events_panel.rs`、`i18n.rs`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
