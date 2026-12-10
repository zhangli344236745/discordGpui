# Proposal

## Why

活动开始前的提醒已存在，但活动正式开始时没有二次通知；已报名成员可能仍在频道外，错过开场。

## What Changes

- 报名记录新增 `start_notified_at`：活动开始通知的幂等标记。
- 后台扫描在活动开始后、结束前为已报名成员投递「活动已开始」通知。
- 修改活动开始时间时同时重置开始通知标记。
- 通知目标与开始前提醒一致：活动频道，否则服务器第一个频道。
- 新增迁移与投递/幂等测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：活动开始通知。

## Impact

- **服务端**：`models/community.py`、`api/v1/events.py`、`services/event_reminders.py`、迁移、pytest。
- **客户端**：无变更，复用现有通知中心与频道跳转。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`client-e2e.sh`、`openspec validate --all --strict`。
