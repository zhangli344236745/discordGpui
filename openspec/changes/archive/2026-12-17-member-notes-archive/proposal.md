# Proposal

## Why

审核备注目前只有删除或按时间清理，管理员无法暂时收起已处理完但仍需保留上下文的备注，导致成员备注浮层越来越长、难以聚焦当前观察。

## What Changes

- `member_notes` 新增 `archived` 布尔字段（默认 false）与迁移。
- 新增归档/恢复接口（`POST .../notes/{id}/archive`、`POST .../notes/{id}/restore`）：需要 `KICK_MEMBERS`，非作者还需 `MANAGE_SERVER`，写入审计日志；重复操作幂等。
- 成员备注列表、全服务器备注列表及导出接口新增 `archived=active|archived|all` 过滤参数，默认 `active`（仅未归档），响应返回 `archived` 字段。
- 清理旧备注保持按时间删除全部（包含已归档），不改变现有清理语义。
- 客户端审核备注浮层新增未归档/已归档/全部筛选，备注行显示归档标记，并提供归档/恢复操作；离线演示模式本地切换。
- 新增中英文文案与接口文档。

## Capabilities

（无新增）

### Modified Capabilities

- `moderation`：审核备注归档/恢复接口、权限、审计与筛选参数。
- `client-platform`：审核备注浮层归档筛选、标记与操作。

## Impact

- **服务端**：`models/guild.py`、`api/v1/members.py`、迁移、`tests/test_member_notes.py`。
- **客户端**：`data/models.rs`、`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/member_notes_panel.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`、`docs/roadmap.md`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
