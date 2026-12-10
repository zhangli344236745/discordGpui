# Proposal

## Why

入群欢迎消息文案固定，无法体现不同服务器的语气与规则；管理员需要可配置模板。

## What Changes

- `servers` 新增 `welcome_message_template`（≤200 字）。
- 欢迎消息支持 `{user}` 与 `{server}` 占位符；为空时使用默认文案。
- 服务器设置概览新增欢迎语模板输入与保存。
- 新增迁移、模板替换与保存测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：欢迎语模板。
- `client-platform`：欢迎语模板编辑。

## Impact

- **服务端**：`models/guild.py`、`schemas/guild.py`、`api/v1/servers.py`、`services/member_join.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`net/hydrate.rs`、`data/models.rs`、`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
