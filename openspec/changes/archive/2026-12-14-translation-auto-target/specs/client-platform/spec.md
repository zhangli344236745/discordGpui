# Spec Delta

## ADDED Requirements

### Requirement: 自动中英翻译

客户端 SHALL 在目标为 auto 时按消息语言选择翻译方向。

#### Scenario: 中文消息

- **WHEN** 消息包含中日韩统一表意文字
- **THEN** 翻译目标为 en

#### Scenario: 非中文消息

- **WHEN** 消息不含上述字符
- **THEN** 翻译目标为 zh

#### Scenario: 设置

- **WHEN** 打开语言设置
- **THEN** 可选择「自动（中↔英）」
