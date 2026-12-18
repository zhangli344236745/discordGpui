# Proposal

## Why

设置页「文字与图片」仍提示“图片与附件的自动预览将在后续版本支持”，且消息中的图片附件无论用户偏好都会自动请求缩略图，无法节省流量或减少误加载。

## What Changes

- 新增持久化偏好 `auto_preview_attachments`（默认开启）与设置页开关「自动预览图片附件」。
- 关闭后消息中的图片附件不再自动请求缩略图，仅显示占位图标；点击附件卡片仍可打开预览弹层按需加载。
- 开启时保持现有缩略图自动加载与缓存行为；替换设置页过时说明文案。
- 更新 OpenSpec 与 roadmap，并补充偏好往返测试与英文文案。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-media`：图片附件自动预览开关与按需加载。

## Impact

- **服务端**：无接口变更。
- **客户端**：`data/persist.rs`、`app.rs`、`ui/chat/messages.rs`、`ui/settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
