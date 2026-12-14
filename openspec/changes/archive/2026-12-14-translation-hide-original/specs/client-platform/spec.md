# Spec Delta

## ADDED Requirements

### Requirement: 翻译隐藏原文

客户端 SHALL 支持翻译时隐藏原文。

#### Scenario: 开启

- **WHEN** 消息已有译文且开关开启
- **THEN** 只显示译文

#### Scenario: 关闭

- **WHEN** 开关关闭
- **THEN** 显示原文与译文

#### Scenario: 未翻译

- **WHEN** 消息没有译文
- **THEN** 始终显示原文

#### Scenario: 持久化

- **WHEN** 重启客户端
- **THEN** 恢复开关状态
