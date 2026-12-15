# Proposal

## Why

审核备注只能按全部记录浏览；长期处理同一成员后，交接时难以只看某位管理员的记录或最近一段时间的结论。

## What Changes

- 列表与 CSV 导出支持 `author_id` 与 `days`（1–3650）过滤。
- 浮层新增作者芯片（全部作者 + 当前结果中的作者）与时间芯片（全部 / 24 小时 / 7 天 / 30 天）。
- 切换筛选触发重新拉取；本地搜索继续叠加在结果上。
- 空结果区分「暂无备注」与「没有匹配」。

## Capabilities

（无新增）

### Modified Capabilities

- `moderation`：审核备注作者/时间过滤与导出。
- `client-platform`：审核备注筛选控件。

## Impact

- **服务端**：`api/v1/members.py`、pytest。
- **客户端**：`net/api.rs`、`data/models.rs`、`app.rs`、`ui/member_notes_panel.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
