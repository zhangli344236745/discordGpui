# Proposal

## Why

JSON 便于系统集成，但运营常用表格软件做排班核对；需要直接导出 CSV。

## What Changes

- 新增 `GET /servers/{id}/oncall/export.csv?days=30`。
- 返回 UTF-8 CSV，列为 date/start/end/user/note。
- 客户端新增「导出 CSV」，本地生成并复制到剪贴板。
- 导出遵循时间窗与未结束轮班过滤。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：值班表 CSV 导出。

## Impact

- **服务端**：`api/v1/servers.py`、pytest。
- **客户端**：`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
