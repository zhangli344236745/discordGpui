# Spec Delta

## ADDED Requirements

### Requirement: 翻译目标同步

服务端 SHALL 按用户保存翻译目标语言。

#### Scenario: 读取

- **WHEN** 用户请求翻译目标
- **THEN** 返回已保存代码或空字符串

#### Scenario: 更新

- **WHEN** 用户设置受支持语言
- **THEN** 持久化并返回该代码

#### Scenario: 非法语言

- **WHEN** 提交不支持代码
- **THEN** 返回 400
