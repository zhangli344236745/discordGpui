# Proposal

## Why

自定义状态自动清除只提供 6 个固定预设，无法填写「20 分钟」「6 小时」等精确时长；清除状态也要先手动清空输入再保存。

## What Changes

- 账户设置新增自定义分钟输入框（1–10080）与「应用自定义」。
- 自定义时长不在预设内时高亮「应用自定义」。
- 非法输入提示且不改变当前选择。
- 新增「清除状态」一键清空状态文本与过期时间并立即保存。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：自定义状态自定义清除分钟数与一键清除。

## Impact

- **客户端**：`app.rs`、`ui/settings/pages.rs`、`i18n.rs`。
- **服务端**：无变更（复用 `custom_status_duration_minutes` 1–10080）。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
