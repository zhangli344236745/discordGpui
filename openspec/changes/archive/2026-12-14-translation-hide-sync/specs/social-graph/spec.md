# Spec Delta

## ADDED Requirements

### Requirement: 翻译隐藏原文同步

服务端 SHALL 按用户保存隐藏原文开关。

#### Scenario: 读取

- **WHEN** 请求翻译偏好
- **THEN** 返回 target 与 hide_original

#### Scenario: 只更新开关

- **WHEN** 提交 hide_original
- **THEN** target 保持不变

#### Scenario: 只更新目标

- **WHEN** 提交 target
- **THEN** hide_original 保持不变
