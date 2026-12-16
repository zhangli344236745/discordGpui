# Proposal

## Why

模板统计已有汇总和 Top 使用者，但看不到近两周每天的使用活跃度。

## What Changes

- 统计接口新增 `daily`：最近 14 天（含今天）每日使用次数，缺失日期补 0。
- 模板页展示 14 天迷你柱状趋势图，无使用日期显示灰色基线。
- 补充每日趋势测试。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-administration`：模板统计每日趋势。
- `client-server-content`：模板页趋势柱状图。

## Impact

- **服务端**：`api/v1/servers.py`、pytest。
- **客户端**：`net/dto.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
