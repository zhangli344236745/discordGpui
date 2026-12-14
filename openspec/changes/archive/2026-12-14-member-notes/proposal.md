# Proposal

## Why

管理成员时缺少可追溯的私有上下文：提醒、观察与处理结论只存在管理员记忆里，换班后信息丢失。

## What Changes

- 新增 `member_notes` 表：服务器、目标成员、作者、正文、时间。
- 新增列表/添加/删除接口，统一要求 `KICK_MEMBERS`；删除本人备注或 `MANAGE_SERVER`。
- 正文 trim 后 1–500 字；目标必须是服务器成员。
- 成员菜单新增「审核备注」，浮层内查看历史、添加、删除。
- 备注仅通过接口按权限拉取，不进入 Gateway 广播，避免全服泄露。
- 添加/删除写入审计日志。

## Capabilities

（无新增）

### Modified Capabilities

- `moderation`：成员审核备注。
- `client-platform`：成员菜单审核备注浮层。

## Impact

- **服务端**：`models/guild.py`、`models/__init__.py`、`schemas/guild_admin.py`、`api/v1/members.py`、迁移、pytest。
- **客户端**：`data/models.rs`、`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/member_menu.rs`、`ui/member_notes_panel.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
