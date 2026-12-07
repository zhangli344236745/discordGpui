# Proposal

## Why

语音消息常包含「稍后处理」的信息，但提醒预览只显示 `[voice]`，看不出内容；语音卡片也缺少直接设置提醒的入口。

## What Changes

- 提醒预览对语音消息显示时长、标签与转写摘要。
- 客户端语音卡片新增提醒按钮，复用现有消息提醒接口。
- 提醒范围仍为 1 分钟–7 天，沿用后台扫描投递。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：语音日程提醒。

## Impact

- **服务端**：`services/reminders.py`、pytest。
- **客户端**：`ui/chat/messages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
