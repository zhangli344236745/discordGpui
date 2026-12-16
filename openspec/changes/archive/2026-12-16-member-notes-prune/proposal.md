# Proposal

## Why

审核备注会持续累积；旧备注长期保留既不必要，也可能包含过期信息。

## What Changes

- 新增 `POST /servers/{id}/member-notes/prune`：删除早于 `days` 天（1–3650）的备注，需 `MANAGE_SERVER`。
- 清理写审计日志并返回删除数量。
- 成员页新增「清理旧备注」：弹层默认 30 天，可修改天数，Enter/按钮提交。
- 非法天数本地提示；成功/无权限/离线/失败提示在成员页显示。

## Capabilities

（无新增）

### Modified Capabilities

- `moderation`：旧审核备注清理。
- `client-platform`：成员页清理旧备注弹层。

## Impact

- **服务端**：`schemas/guild_admin.py`、`api/v1/members.py`、pytest。
- **客户端**：`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`、`ui/member_notes_prune_dialog.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
