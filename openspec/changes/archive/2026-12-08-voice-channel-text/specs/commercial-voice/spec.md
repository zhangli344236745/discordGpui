# Spec Delta

## ADDED Requirements

### Requirement: 语音频道文字聊天

系统 SHALL 允许在语音与 Stage 频道收发普通文字消息。

#### Scenario: 点击语音频道

- **WHEN** 用户点击语音频道
- **THEN** 打开该频道聊天并加入语音；再次点击离开但保留聊天

#### Scenario: 发送消息

- **WHEN** 用户在语音频道输入并发送文字
- **THEN** 消息按频道权限、审核与慢速模式正常落库并广播

#### Scenario: 加载历史

- **WHEN** 用户打开语音频道聊天
- **THEN** 拉取与文本频道一致的历史消息

#### Scenario: 频道图标

- **WHEN** 聊天头部显示语音或 Stage 频道
- **THEN** 使用对应语音图标而不是文本井号

#### Scenario: 论坛差异

- **WHEN** 频道是论坛频道
- **THEN** 仍使用帖子，不接受普通消息

### Requirement: 语音频道会话记录

系统 SHALL 在本机记录语音频道的加入时间与停留时长。

#### Scenario: 记录会话

- **WHEN** 用户离开语音或切换到另一个语音频道
- **THEN** 写入一条包含服务器、频道、加入时间与停留时长的记录

#### Scenario: 查看记录

- **WHEN** 用户在语音频道打开「语音记录」
- **THEN** 显示当前频道的记录与进行中的会话

#### Scenario: 上限

- **WHEN** 记录超过 30 条
- **THEN** 丢弃最旧的记录

#### Scenario: 清空

- **WHEN** 用户点击「清空」
- **THEN** 只删除当前频道的记录

#### Scenario: 本地存储

- **WHEN** 用户重启客户端
- **THEN** 历史记录不保证保留（仅本次运行有效）
