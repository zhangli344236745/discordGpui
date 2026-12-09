# Spec Delta

## ADDED Requirements

### Requirement: 消息工具英文化

客户端 SHALL 在 English 下翻译消息工具、通知面板与帮助/举报弹窗。

#### Scenario: 消息操作

- **WHEN** 打开消息操作菜单
- **THEN** 回复、编辑、删除、转发、收藏等使用英文

#### Scenario: 送达状态

- **WHEN** 显示自己消息的送达状态
- **THEN** Sending/Sent/Delivered/Read 等使用英文

#### Scenario: 投票

- **WHEN** 显示投票选项与票数
- **THEN** votes/single choice/multiple choice/Ended 使用英文

#### Scenario: 未读与话题

- **WHEN** 显示未读定位或话题回复徽标
- **THEN** 使用英文计数模板

#### Scenario: 收件箱

- **WHEN** 显示收件箱操作
- **THEN** Mark all read/Mark unread/Mute/Clear 使用英文

#### Scenario: 帮助中心

- **WHEN** 打开帮助中心
- **THEN** 标题、分类、要点与空状态使用英文

#### Scenario: 举报/申诉

- **WHEN** 打开举报或申诉弹窗
- **THEN** 标题、说明与提交按钮使用英文

#### Scenario: 未覆盖文案

- **WHEN** 字符串未收录
- **THEN** 回退中文，不影响功能
