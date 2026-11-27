# Spec Delta

## ADDED Requirements

### Requirement: 长会话渲染与驻留上限

客户端 SHALL 渲染消息时避免复制整个列表，并 MUST 将频道常驻消息限制在固定上限内；
被裁剪的历史 MUST 能通过分页重新加载。

#### Scenario: 每帧零拷贝

- **WHEN** 聊天区渲染
- **THEN** 直接读取当前消息切片，不构造整份 `Vec<Message>` 副本

#### Scenario: 超过上限

- **WHEN** 频道消息超过 600 条且用户位于底部时收到新消息
- **THEN** 从最旧开始裁剪到 600 条，`has_more` 变为 true，视图保持贴底

#### Scenario: 重新加载历史

- **WHEN** 用户点击「加载更早」
- **THEN** 以当前最早消息 id 为游标拉取更早一页，裁剪掉的消息重新出现

#### Scenario: 向上翻阅

- **WHEN** 用户不在底部（正在看历史）
- **THEN** 不执行裁剪，避免视口跳动
