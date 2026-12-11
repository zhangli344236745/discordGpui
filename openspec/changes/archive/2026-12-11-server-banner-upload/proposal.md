# Proposal

## Why

服务器图标上传后仍缺少品牌横幅；发现页详情顶部没有视觉展示区域。

## What Changes

- `servers` 新增 `banner_url`。
- 新增上传/移除横幅接口，复用附件上传与图片校验。
- 概览页新增横幅预览、上传与移除。
- 发现页服务器详情顶部展示横幅。
- 新增迁移与接口测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：服务器横幅上传。
- `client-platform`：服务器横幅展示。

## Impact

- **服务端**：`models/guild.py`、`schemas/guild.py`、`api/v1/servers.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`net/hydrate.rs`、`data/models.rs`、`data/seed.rs`、`app.rs`、`ui/server_settings/pages.rs`、`ui/discover.rs`、`i18n.rs`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
