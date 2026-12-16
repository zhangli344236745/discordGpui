# Proposal

## Why

拒绝加入申请时无法说明原因，被拒用户也可以立刻反复申请，增加管理员负担。

## What Changes

- `join_requests` 新增 `reject_reason` 与 `decided_at`。
- 拒绝接口接受可选 `reason`（≤200 字），通知申请人时附带原因。
- 被拒绝后 24 小时冷却：发现页与邀请链接重新申请返回 403 并提示约需等待小时数。
- 冷却结束可重新申请，复用原记录；通过申请记录决策时间。
- 管理端拒绝改为弹层填写理由（可选，Enter 提交）。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-administration`：拒绝理由与再申请冷却。
- `client-server-content`：拒绝理由弹层。

## Impact

- **服务端**：`models/guild.py`、`schemas/guild.py`、`services/guild_admin.py`、`api/v1/servers.py`、`api/v1/invites.py`、迁移、pytest。
- **客户端**：`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`、`ui/join_reject_dialog.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
