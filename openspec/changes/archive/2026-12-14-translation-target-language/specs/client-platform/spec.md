# Spec Delta

## ADDED Requirements

### Requirement: 翻译目标语言

客户端 SHALL 允许选择消息翻译目标语言。

#### Scenario: 跟随界面

- **WHEN** 目标为空
- **THEN** 使用当前界面语言对应的 zh/en

#### Scenario: 指定语言

- **WHEN** 选择中文、English、日本語等
- **THEN** 翻译请求携带该代码

#### Scenario: 持久化

- **WHEN** 重启客户端
- **THEN** 恢复上次目标语言

#### Scenario: 导出偏好

- **WHEN** 导出偏好
- **THEN** 包含 translation_target
