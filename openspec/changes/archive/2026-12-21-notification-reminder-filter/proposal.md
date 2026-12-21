# Proposal

## Why

收件箱支持按来源筛选提及/私信/频道/好友请求/系统/活动，但提醒通知（`kind=reminder`）没有独立筛选项，只能混在全部通知中查看。

## What Changes

- `NotificationFilter` 新增 `Reminder`（提醒）并纳入 `ALL` 筛选列表；`matches_kind` 匹配 `NotificationKind::Reminder`。
- 收件箱筛选 chips 自动新增「提醒」及计数。
- 补充筛选匹配测试、OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `search-and-notifications`：收件箱按提醒通知筛选。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
