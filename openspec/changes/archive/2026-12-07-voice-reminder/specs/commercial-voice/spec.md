# Spec Delta

## ADDED Requirements

### Requirement: 语音消息提醒

语音消息 SHALL 支持设置到期提醒。

#### Scenario: 语音预览

- **WHEN** 对语音消息设置提醒
- **THEN** 提醒正文包含时长、标签与转写摘要

#### Scenario: 卡片入口

- **WHEN** 点击语音卡片提醒按钮
- **THEN** 打开提醒弹层并可选择时间

#### Scenario: 到期投递

- **WHEN** 到达提醒时间
- **THEN** 用户收到包含语音摘要的通知

#### Scenario: 取消

- **WHEN** 用户在提醒弹层取消
- **THEN** 该提醒不再投递
