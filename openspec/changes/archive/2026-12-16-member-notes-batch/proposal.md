# Proposal

## Why

审核备注只能按单个成员查看或复制；交接与审计需要一次导出全服务器的备注。

## What Changes

- 新增 `GET /servers/{id}/member-notes`：返回全服务器备注（目标成员、作者、时间、正文），支持 `author_id`/`days`。
- 新增 `GET /servers/{id}/member-notes/export`：CSV 导出（目标 ID/名称、时间、作者、正文）。
- 均要求 `KICK_MEMBERS`，最多 5000 条。
- 成员页搜索行新增「导出审核备注」：拉取并复制 CSV 到剪贴板，显示结果提示。

## Capabilities

（无新增）

### Modified Capabilities

- `moderation`：全服务器审核备注查询与导出。
- `client-platform`：成员页批量导出入口。

## Impact

- **服务端**：`api/v1/members.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
