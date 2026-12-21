# Proposal

## Why

收件箱可对某条通知的来源执行「静音」，但已静音来源只在收件箱顶部以紧凑标签显示；用户不打开收件箱时难以发现或集中管理这些静音来源。

## What Changes

- 设置页「通知」新增「已静音的通知来源」分区：列出已静音来源标签，提供逐条「取消静音」与「全部取消静音」。
- 新增 `clear_muted_notification_targets` 清空并持久化静音列表。
- 补充中英文文案、OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `search-and-notifications`：设置页管理已静音通知来源。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
