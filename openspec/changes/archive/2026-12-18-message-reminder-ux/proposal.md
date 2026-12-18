# Proposal

## Why

消息提醒浮层的自定义分钟输入只能点击按钮提交，键盘回车无效；某条消息存在多条待处理提醒时只能逐条取消。

## What Changes

- 自定义提醒输入支持回车直接创建；输入变化时清除旧的校验提示。
- 提醒浮层「待处理提醒」标题旁新增「全部取消」按钮：逐个调用取消接口后刷新该消息的提醒列表。
- 补充英文文案、OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `search-and-notifications`：消息提醒输入回车提交与全部取消。

## Impact

- **服务端**：无接口变更（复用单条取消接口）。
- **客户端**：`app.rs`、`ui/chat/reminder_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
