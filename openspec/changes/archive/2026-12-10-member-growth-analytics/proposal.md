# Proposal

## Why

邀请统计只能看到邀请带来的增长，无法区分加入来源，也看不到成员离开；管理员缺少完整的成员增长视图。

## What Changes

- 新增 `member_events` 表，记录加入/离开事件与来源。
- 在创建服务器、邀请加入、发现页加入、主动离开时写入事件。
- 新增 `GET /servers/{id}/member-analytics?days=N`：
  - 加入、离开、净增；
  - 每日趋势；
  - 加入来源排行。
- 服务器设置「增长」页新增成员增长卡片与 7/30/90 天切换。
- 新增迁移、接口与统计测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：成员加入/离开事件与增长统计。
- `client-platform`：成员增长卡片。

## Impact

- **服务端**：`models/guild.py`、`api/v1/servers.py`、`api/v1/invites.py`、`services/member_events.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
