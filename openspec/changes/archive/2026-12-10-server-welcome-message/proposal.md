# Proposal

## Why

新成员加入后频道里没有欢迎提示，管理员需要手动打招呼；缺少可配置的入群引导。

## What Changes

- `servers` 新增 `welcome_channel_id`。
- 成员通过邀请或发现页加入时，在配置的文字频道发送一条系统欢迎消息。
- 欢迎消息由系统机器人发出，实时广播到频道。
- 服务器设置「概览」新增入群欢迎频道选择（关闭 / 前 6 个文字频道）。
- 新增迁移、接口与消息测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：入群欢迎消息。
- `client-platform`：欢迎频道设置。

## Impact

- **服务端**：`models/guild.py`、`schemas/guild.py`、`api/v1/servers.py`、`api/v1/invites.py`、`services/member_join.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`net/hydrate.rs`、`data/models.rs`、`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
