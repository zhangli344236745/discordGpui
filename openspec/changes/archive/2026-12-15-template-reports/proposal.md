# Proposal

## Why

公开模板目录允许任何用户分享结构，但缺少举报与下架通道；不当内容无法从目录移除。

## What Changes

- 新增 `template_reports` 表与模板 `taken_down` 字段。
- 新增 `POST /templates/{code}/report`：登录用户举报，按举报人去重，并通知配置的平台管理员。
- 公开目录/摘要/按码创建过滤已下架模板。
- 新增平台管理员接口：待处理举报列表、下架/驳回、直接下架/恢复。
- 模板详情新增「举报模板」弹层：原因选项 + 补充说明 + 提交。

## Capabilities

（无新增）

### Modified Capabilities

- `moderation`：模板举报与下架。
- `client-server-content`：模板举报入口。

## Impact

- **服务端**：`models/guild.py`、`models/__init__.py`、`schemas/guild.py`、`api/v1/servers.py`、`api/v1/admin.py`、迁移、pytest。
- **客户端**：`net/api.rs`、`app.rs`、`ui/discover.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
