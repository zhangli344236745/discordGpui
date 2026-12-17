# Proposal

## Why

审批入群目前只能设置一个问题，管理员无法用多题筛掉不合适的申请者；申请人也只能看到单个输入框。

## What Changes

- 服务器新增 `join_questions`（有序列表，最多 3 个，每个 1–200 字）；`join_question` 保留为首题兼容字段。
- PATCH `/servers/{id}` 接受 `join_questions`，校验数量与空白；兼容旧 `join_question` 单题写入。
- 发现页加入接受 `answers`（≤3 个，每个 ≤500 字）；申请记录 `questions` / `answers` 快照，重复申请整组覆盖；邀请申请记录问题快照与等长空回答。
- 加入申请列表与分页返回 `questions` / `answers`，同时保留 `question` / `answer` 首题兼容字段。
- 客户端服务器概览支持添加/移除/查看最多 3 个问题；发现页回答弹层按问题数量渲染 1–3 个输入框；申请行展示全部问答。
- 旧数据/旧接口回退：`join_questions` 为空时从 `join_question` 推导单题；`questions` 为空时从 `question` 推导单题；`answers` 缺失时回退首题 `answer`。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-administration`：多入群问题、整组回答与兼容字段。
- `client-server-content`：多问题编辑、多输入回答弹层与多问答展示。

## Impact

- **服务端**：`models/guild.py`、`schemas/guild.py`、`api/v1/servers.py`、`api/v1/invites.py`、迁移 `f3a4b5c6d7e9`、`tests/test_join_requests.py`。
- **客户端**：`data/models.rs`、`data/seed.rs`、`net/dto.rs`、`net/hydrate.rs`、`net/api.rs`、`app.rs`、`ui/discover_join_dialog.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
