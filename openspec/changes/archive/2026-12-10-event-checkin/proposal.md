# Proposal

## Why

活动只有报名数，无法知道实际到场情况；管理员在活动进行中缺少签到入口，结束后也没有出席数据。

## What Changes

- 报名记录新增 `checked_in_at`。
- 新增 `PUT /events/{id}/checkin`：已报名成员签到/取消签到。
- 活动输出新增 `checked_in` 与 `checked_in_count`。
- 客户端活动卡片在已报名且进行中时显示「签到 / 已签到」与签到人数。
- 新增迁移、接口与幂等测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：活动签到。
- `client-platform`：活动卡片签到入口与出席统计。

## Impact

- **服务端**：`models/community.py`、`api/v1/events.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`net/hydrate.rs`、`data/models.rs`、`app.rs`、`ui/events_panel.rs`、`i18n.rs`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
