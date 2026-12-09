# Spec Delta

## ADDED Requirements

### Requirement: 核心动态文案英文化

客户端 SHALL 在 English 下翻译聊天、语音与搜索的核心动态文案。

#### Scenario: 新消息

- **WHEN** 显示未读分隔线
- **THEN** 使用英文计数与「jump to latest」

#### Scenario: 转发与回复

- **WHEN** 显示转发来源或回复引用
- **THEN** 使用 English「Forwarded from / Replying to」

#### Scenario: 译文与语音

- **WHEN** 显示译文标题、语音播放列表或语音管理
- **THEN** 使用英文模板与原有计数

#### Scenario: 搜索

- **WHEN** 显示搜索结果标题
- **THEN** 使用英文引号与「results」

#### Scenario: 欢迎语

- **WHEN** 会话为空
- **THEN** 使用 English「Welcome to #channel」

#### Scenario: 回归守卫

- **WHEN** UI 新增直接中文 `.child("...")` 未包装
- **THEN** i18n 测试失败并指出文件与行
