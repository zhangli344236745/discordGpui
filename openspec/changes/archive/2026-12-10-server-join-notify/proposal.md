# Proposal

## Why

新成员加入后管理员没有任何提示；邀请增长数据只能事后查看，无法及时欢迎新成员或发现异常加入。

## What Changes

- `servers` 新增 `join_notify`（默认开启）。
- 通过邀请或发现页加入时，向服务器所有者写入一条「新成员加入」通知。
- 通知目标为服务器第一个频道，点击可跳转。
- 服务器设置「概览」新增新成员通知启用/关闭。
- 新增迁移、接口与通知测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：新成员加入通知。
- `client-platform`：服务器设置新成员通知开关。

## Impact

- **服务端**：`models/guild.py`、`schemas/guild.py`、`api/v1/servers.py`、`api/v1/invites.py`、`services/member_join.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`net/hydrate.rs`、`data/models.rs`、`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
