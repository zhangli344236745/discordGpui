# Proposal

## Why

消息翻译目标固定跟随界面语言；用户可能希望界面中文但翻译成英文，或阅读多语言社区时切换目标。

## What Changes

- 用户偏好新增 `translation_target`。
- 语言设置新增「翻译目标语言」Chip：跟随界面 / 中文 / English / 日本語 / 한국어 / Français / Deutsch / Español / Русский。
- 翻译请求使用该目标；为空时回退界面语言。
- 偏好写入本地文件与导出。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：消息翻译目标语言偏好。

## Impact

- **客户端**：`app.rs`、`data/persist.rs`、`ui/settings/pages.rs`。
- **服务端**：无变更（翻译接口已接收 target）。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
