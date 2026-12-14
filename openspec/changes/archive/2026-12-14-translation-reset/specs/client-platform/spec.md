# Spec Delta

## ADDED Requirements

### Requirement: 翻译偏好重置

客户端 SHALL 支持一键重置翻译偏好。

#### Scenario: 重置

- **WHEN** 点击「重置翻译偏好」
- **THEN** 目标恢复跟随界面且隐藏原文关闭

#### Scenario: 同步

- **WHEN** 在线重置
- **THEN** 服务端翻译偏好同步更新

#### Scenario: 失败

- **WHEN** 同步失败
- **THEN** 保留本地默认并提示
