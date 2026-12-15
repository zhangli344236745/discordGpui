# Proposal

## Why

创建服务器只能从固定内置模板或手工铺频道；社区运营者无法把成熟结构分享给他人复用。

## What Changes

- 新增 `server_templates` 表：分享码、名称、说明、来源服务器、结构 JSON、使用次数。
- 新增保存 / 列表 / 删除接口（`MANAGE_SERVER`）与公开模板码摘要接口。
- 创建服务器支持 `template_code`：按模板结构铺分类与频道并累加使用次数。
- 客户端服务器设置新增「服务器模板」页：保存当前结构、复制模板码、删除。
- 新建服务器弹层新增模板码输入；填写时优先于内置模板卡片。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-administration`：服务器模板保存与使用。
- `client-server-content`：模板设置页与创建入口。

## Impact

- **服务端**：`models/guild.py`、`models/__init__.py`、`schemas/guild.py`、`api/v1/servers.py`、`api/v1/__init__.py`、迁移、pytest。
- **客户端**：`data/models.rs`、`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/*`、`ui/create_dialog.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
