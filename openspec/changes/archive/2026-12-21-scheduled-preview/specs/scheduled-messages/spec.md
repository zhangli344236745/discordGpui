# Spec Delta

## ADDED Requirements

### Requirement: 定时消息待发送摘要

定时消息浮层的待发送列表 SHALL 显示文本与附件数量的摘要。

#### Scenario: 仅附件

- **WHEN** 定时消息正文为空但包含 2 个附件
- **THEN** 列表项显示 `2 个附件`（英文界面 `2 attachments`）

#### Scenario: 文本与附件

- **WHEN** 定时消息包含文本和 1 个附件
- **THEN** 列表项显示截断后的文本并追加 ` · +1`；文本超过 28 字时截断并加省略号

#### Scenario: 空消息

- **WHEN** 定时消息既无文本也无附件
- **THEN** 列表项显示 `（空消息）`（英文 `(empty message)`）
