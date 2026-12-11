# Proposal

## Why

服务器图标只能使用首字符与颜色，商业社区无法上传品牌图标；服务器栏与设置预览也缺少图片能力。

## What Changes

- `servers` 新增 `icon_url`。
- 新增上传/移除图标接口：
  - 上传图片附件后设置服务器图标；
  - 校验图片类型与上传者；
  - 移除恢复首字符徽标。
- 客户端概览页新增上传/移除图标。
- 服务器栏与设置预览渲染上传图标。
- 新增迁移、接口与权限测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：服务器图标上传。
- `client-platform`：服务器图标上传与展示。

## Impact

- **服务端**：`models/guild.py`、`schemas/guild.py`、`api/v1/servers.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`net/hydrate.rs`、`data/models.rs`、`data/seed.rs`、`app.rs`、`ui/server_rail.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
