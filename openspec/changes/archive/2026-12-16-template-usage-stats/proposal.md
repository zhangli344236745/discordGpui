# Proposal

## Why

模板只累计总使用次数，运营者看不到近期活跃度与最近使用时间，难以判断模板是否仍有价值。

## What Changes

- 新增 `template_uses` 表记录每次创建/应用（模板、用户、服务器、类型、时间）。
- 创建服务器使用模板与模板合并到已有服务器时写入使用记录。
- 新增 `GET /servers/{id}/templates/stats`：返回总使用、近 30 天使用、每模板明细与最近使用时间（需 `MANAGE_SERVER`）。
- 服务器模板页展示总使用、近 30 天与每个模板的近期统计。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-administration`：模板使用记录与统计接口。
- `client-server-content`：模板页使用统计展示。

## Impact

- **服务端**：`models/guild.py`、`models/__init__.py`、`api/v1/servers.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
