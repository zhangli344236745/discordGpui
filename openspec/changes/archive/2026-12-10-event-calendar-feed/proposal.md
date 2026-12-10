# Proposal

## Why

服务器活动只在客户端内可见，成员无法把活动加入系统日历；管理员也缺少对外发布日程的方式。

## What Changes

- 服务器新增 `event_feed_token_hash`，支持生成/撤销活动只读 iCal 订阅链接。
- 新增公开 `GET /event-feeds/{token}.ics`：
  - 输出未来 180 天活动；
  - 含标题、描述、地点（频道名）、开始/结束时间；
  - iCal 字段按规范转义。
- 活动面板新增「订阅日历」按钮，生成链接并复制到剪贴板。
- 新增迁移、订阅/撤销/转义测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：服务器活动 iCal 订阅。
- `client-platform`：活动订阅入口。

## Impact

- **服务端**：`models/guild.py`、`api/v1/events.py`、`api/v1/event_feed.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/events_panel.rs`、`i18n.rs`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
