# Spec Delta

## ADDED Requirements

### Requirement: 核心界面英文化

客户端 SHALL 在语言设为 English 时翻译核心聊天、语音与通话界面。

#### Scenario: 切换语言

- **WHEN** 用户在设置中选择 English
- **THEN** 已覆盖的核心界面立即显示英文

#### Scenario: 聊天头部

- **WHEN** 显示在线状态、群成员数或通话状态
- **THEN** 使用当前语言的文案

#### Scenario: 输入框

- **WHEN** 显示发送、取消、回复、成员选择或语音上传
- **THEN** 使用当前语言的文案

#### Scenario: 语音房间

- **WHEN** 显示静音、摄像头、共享、区域、诊断或音板
- **THEN** 使用当前语言的文案

#### Scenario: 通话

- **WHEN** 显示通话记录、群组通话控制或摘要卡片
- **THEN** 使用当前语言的文案

#### Scenario: 动态文本

- **WHEN** 文案包含人数、时长、相对时间或网络指标
- **THEN** 按语言选择对应模板

#### Scenario: 未覆盖文案

- **WHEN** 字符串尚未加入英文表
- **THEN** 回退中文，不影响功能

#### Scenario: 持久化

- **WHEN** 重启客户端
- **THEN** 继续使用上次选择的语言
