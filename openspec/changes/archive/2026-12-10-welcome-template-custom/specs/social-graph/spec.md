# Spec Delta

## ADDED Requirements

### Requirement: 欢迎语模板

服务器 SHALL 支持自定义入群欢迎语。

#### Scenario: 模板替换

- **WHEN** 配置了含 `{user}` 与 `{server}` 的模板
- **THEN** 欢迎消息替换为成员名与服务器名

#### Scenario: 默认文案

- **WHEN** 模板为空
- **THEN** 使用默认欢迎语

#### Scenario: 长度上限

- **WHEN** 模板超过 200 字
- **THEN** PATCH 拒绝请求

#### Scenario: 关闭欢迎

- **WHEN** 欢迎频道为 None
- **THEN** 不发送消息，模板保留
