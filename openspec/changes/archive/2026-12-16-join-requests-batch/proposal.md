# Proposal

## Why

申请较多时管理员只能逐条点击通过，处理效率低。

## What Changes

- 新增 `POST /servers/{id}/join-requests/batch`：最多 50 条，支持 approve / reject（可带拒绝理由）。
- 只处理 pending 记录；非 pending 或不存在计入 `skipped`。
- 通过复用审批流程（邀请次数、成员加入、通知、MEMBER_JOIN 事件）；拒绝复用拒绝流程。
- 加入申请页在多于 1 条时显示「全部通过」，成功后提示通过数量并刷新。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-administration`：加入申请批量处理。
- `client-server-content`：加入申请页全部通过入口。

## Impact

- **服务端**：`schemas/guild.py`、`api/v1/servers.py`、pytest。
- **客户端**：`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
