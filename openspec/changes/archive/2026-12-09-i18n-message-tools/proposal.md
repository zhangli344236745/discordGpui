# Proposal

## Why

核心聊天与设置已英文化，但消息操作菜单、送达状态、投票、未读定位、话题徽标、收件箱、帮助中心与举报/申诉弹窗仍显示中文。

## What Changes

- 翻译消息工具：
  - 回复/编辑/删除/转发/收藏/标记重要；
  - 送达状态（发送中、已发送、已送达、已读）；
  - 投票票数与选项、未读定位、话题回复徽标；
  - 语音管理与批量转写按钮。
- 翻译收件箱：
  - 全部已读、标为未读、静音、清除与空状态。
- 翻译帮助中心标题、分类、要点与无结果提示。
- 翻译举报与申诉弹窗标题、说明和提交按钮。
- 补充字典测试。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：消息工具与弹窗英文化（第四批）。

## Impact

- **客户端**：`src/i18n.rs`、`src/ui/chat/messages.rs`、`src/ui/chat/inbox_panel.rs`、`src/ui/help_center.rs`、`src/ui/chat/report_dialog.rs`、`src/ui/chat/appeal_dialog.rs`。
- **服务端**：无改动。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`（英文界面）、`scripts/voice-e2e.sh`、`pytest`、`openspec validate --all --strict`。
