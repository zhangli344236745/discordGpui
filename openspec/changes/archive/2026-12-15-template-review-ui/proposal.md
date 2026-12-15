# Proposal

## Why

模板举报与下架接口已存在，但平台管理员只能在接口层操作，没有可视化审核入口。

## What Changes

- 用户设置新增平台管理员可见的「模板审核」分类。
- 拉取待处理模板举报，展示模板名称/分享码、举报人、时间、原因与补充说明。
- 每条举报提供「下架模板」与「驳回」。
- 处理成功刷新列表；非管理员/失败显示提示。
- 设置搜索关键词与中英文文案补齐。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：平台管理员模板审核页。

## Impact

- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/settings/mod.rs`、`ui/settings/sidebar.rs`、`ui/settings/pages.rs`、`i18n.rs`。
- **服务端**：无变更（复用 `/admin/template-reports`）。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
