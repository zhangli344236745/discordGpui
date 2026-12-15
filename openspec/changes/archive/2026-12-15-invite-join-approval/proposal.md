# Proposal

## Why

服务器开启加入审批后，发现页加入需要审批，但邀请链接仍直接放行，绕过入口审核。

## What Changes

- `join_requests` 新增 `invite_code`，记录申请来源邀请。
- 接受邀请时若服务器开启 `join_approval` 且用户非成员：创建/复用加入申请并返回 `pending`，不立即加入。
- 审批通过后消耗一次邀请次数并写入邀请使用记录；拒绝不消耗。
- 客户端接受邀请收到 `pending` 时提示等待审批，不刷新成员结构。
- 通知所有者时说明「通过邀请申请加入」。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-administration`：邀请加入受审批约束。
- `client-server-content`：邀请待审批提示。

## Impact

- **服务端**：`models/guild.py`、`api/v1/invites.py`、`api/v1/servers.py`、迁移、pytest。
- **客户端**：`app.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
