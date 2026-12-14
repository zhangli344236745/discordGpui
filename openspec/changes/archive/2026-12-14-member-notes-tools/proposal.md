# Proposal

## Why

成员审核备注只能逐条浏览；备注较多时难以查找，也无法快速交接或留档。

## What Changes

- 新增 `GET /servers/{id}/members/{uid}/notes/export`：按权限导出 CSV（时间、作者、正文）。
- 浮层新增本地搜索：按正文与作者实时筛选。
- 新增「复制 CSV」：把当前筛选结果复制到剪贴板，便于交接。
- 错误与成功提示颜色区分。

## Capabilities

（无新增）

### Modified Capabilities

- `moderation`：审核备注 CSV 导出。
- `client-platform`：审核备注搜索与剪贴板导出。

## Impact

- **服务端**：`api/v1/members.py`、pytest。
- **客户端**：`app.rs`、`ui/member_notes_panel.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
