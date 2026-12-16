# Spec Delta

## ADDED Requirements

### Requirement: 译文逐条查看原文

客户端 SHALL 在隐藏原文开启时允许逐条展开某条消息的原文。

#### Scenario: 展开

- **WHEN** 开启隐藏原文且点击某条译文的「查看原文」
- **THEN** 该条消息显示原文，按钮变为「收起原文」

#### Scenario: 收起

- **WHEN** 再次点击「收起原文」
- **THEN** 该条消息恢复只显示译文

#### Scenario: 互不影响

- **WHEN** 展开一条消息原文
- **THEN** 其它译文消息仍保持隐藏原文

#### Scenario: 全局关闭

- **WHEN** 隐藏原文开关关闭
- **THEN** 不显示查看原文按钮，原文与译文同时展示

#### Scenario: 未翻译

- **WHEN** 消息没有译文
- **THEN** 始终显示原文
