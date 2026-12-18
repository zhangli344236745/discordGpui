# Spec Delta

## ADDED Requirements

### Requirement: 活动信息复制分享

客户端 SHALL 允许用户复制活动摘要信息到剪贴板，并在英文界面显示本地化活动相对时间。

#### Scenario: 复制活动摘要

- **WHEN** 用户点击活动卡片的复制按钮
- **THEN** 剪贴板写入包含标题、状态、时间、地点、发起人、时长与描述（非空时）的文本，并提示已复制活动信息

#### Scenario: 英文摘要与时间

- **WHEN** 英文界面复制或查看活动
- **THEN** 摘要使用英文标签与 `[Event]` 标题，相对时间显示 `Starts in ...` / `Live · started ...` / `Ended ...` 等英文格式

#### Scenario: 中文摘要兼容

- **WHEN** 中文界面复制活动
- **THEN** 摘要保持 `【活动】` 与中文状态、时间、地点、发起人、时长格式
