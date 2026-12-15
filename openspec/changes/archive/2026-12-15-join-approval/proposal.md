# Proposal

## Why

公开服务器加入即成为成员，无法在入口控制质量；社区需要管理员审批后再放行。

## What Changes

- `servers` 新增 `join_approval`；服务器概览新增「加入需要审批」开关。
- 发现页加入在开启审批时创建/复用加入申请并返回 `pending`，通知服务器所有者。
- 新增待处理申请列表、通过、拒绝接口（需 `MANAGE_SERVER`）。
- 通过时复用成员加入流程（@everyone、自动角色、欢迎语、MEMBER_JOIN），并通知申请人。
- 服务器设置新增「加入申请」页；发现页加入后提示等待审批。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-administration`：加入审批与申请处理。
- `client-server-content`：加入申请设置页与发现页待审批提示。

## Impact

- **服务端**：`models/guild.py`、`models/__init__.py`、`schemas/guild.py`、`api/v1/servers.py`、迁移、pytest。
- **客户端**：`data/models.rs`、`net/dto.rs`、`net/api.rs`、`net/hydrate.rs`、`app.rs`、`ui/server_settings/*`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
