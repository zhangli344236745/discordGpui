# Proposal

## Why

活动结束后没有回顾触达；报名成员不知道活动已结束，管理员也缺少把报名/签到结果推送给参与者的手段。

## What Changes

- 报名记录新增 `end_notified_at`。
- 后台扫描已结束活动，为报名成员投递一次回顾通知，内容含报名人数与签到人数。
- 修改活动开始时间时同时重置回顾标记。
- 通知目标复用活动频道或服务器第一个频道。
- 新增迁移与投递/幂等/统计测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：活动结束回顾通知。

## Impact

- **服务端**：`models/community.py`、`api/v1/events.py`、`services/event_reminders.py`、迁移、pytest。
- **客户端**：无变更，复用通知中心。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`client-e2e.sh`、`openspec validate --all --strict`。
