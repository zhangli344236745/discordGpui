# Proposal

## Why

开启加入审批后，管理员只能看到申请人名字；缺少自定义入群问题与回答，无法判断是否放行。

## What Changes

- `servers` 新增 `join_question`（≤200 字）；服务器概览可编辑并保存。
- 发现页加入支持可选 `answer`（≤500 字）；审批开启时申请记录问题快照与回答。
- 加入申请分页返回 `question` 与 `answer`；邀请申请同样记录问题快照（回答为空）。
- 探索页加入遇到带问题的服务器弹出回答弹层；带回答提交。
- 加入申请行展示问题与回答（未回答有占位）。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-administration`：入群问题与申请回答。
- `client-server-content`：入群问题设置、回答弹层与申请展示。

## Impact

- **服务端**：`models/guild.py`、`schemas/guild.py`、`api/v1/servers.py`、`api/v1/invites.py`、迁移、pytest。
- **客户端**：`data/models.rs`、`data/seed.rs`、`net/dto.rs`、`net/hydrate.rs`、`net/api.rs`、`app.rs`、`ui/discover.rs`、`ui/discover_join_dialog.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
