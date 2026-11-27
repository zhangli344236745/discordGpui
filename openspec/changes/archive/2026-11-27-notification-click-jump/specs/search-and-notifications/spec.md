# Spec Delta

## ADDED Requirements

### Requirement: 通知点击跳转

系统通知 SHALL 在点击后打开对应会话：频道消息跳到所属服务器与频道，私信跳到对应好友。
跳转 MUST 不依赖用户手动搜索。

#### Scenario: 点击私信通知

- **WHEN** 用户点击「@好友」通知
- **THEN** 客户端切到该私信，按未读位置展示消息，输入框 placeholder 指向该好友

#### Scenario: 点击频道通知

- **WHEN** 用户点击「服务器 · 频道」通知
- **THEN** 客户端切到该服务器的频道，并刷新已读状态与消息

#### Scenario: 会话尚未同步

- **WHEN** 点击时该频道/私信尚未出现在本地映射
- **THEN** 请求保留并在结构刷新后重试，不丢失

#### Scenario: 未安装 terminal-notifier

- **WHEN** 系统没有 terminal-notifier
- **THEN** 仍使用系统通知提醒，但点击不跳转（保持原有行为）
