# Proposal

## Why

翻译目标与隐藏原文组合后，用户想恢复默认需要逐项修改；缺少一键重置。

## What Changes

- 语言设置新增「重置翻译偏好」。
- 重置为：目标跟随界面、隐藏原文关闭。
- 在线同步服务端，失败提示但保留本地。
- 不新增后端字段。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：翻译偏好重置。

## Impact

- **客户端**：`net/api.rs`、`app.rs`、`ui/settings/pages.rs`、`i18n.rs`。
- **服务端**：无变更（复用翻译偏好 PATCH）。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
