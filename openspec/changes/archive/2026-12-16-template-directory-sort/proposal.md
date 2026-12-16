# Proposal

## Why

探索页模板目录只能按使用次数排序，新分享的模板会被热门模板淹没，无法按最新浏览。

## What Changes

- `GET /templates` 新增 `sort=popular|recent`（非法值 422）；`recent` 按创建时间倒序。
- 探索页模板目录新增「热门 / 最新」排序芯片，切换重新拉取。
- 模板页趋势图下方补充「近 14 天 · 起始日期 – 结束日期」标签。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-administration`：公开模板目录排序参数。
- `client-server-content`：模板目录排序切换与趋势日期标签。

## Impact

- **服务端**：`api/v1/servers.py`、pytest。
- **客户端**：`net/api.rs`、`app.rs`、`ui/discover.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
