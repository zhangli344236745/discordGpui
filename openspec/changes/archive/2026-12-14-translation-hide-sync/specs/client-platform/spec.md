# Spec Delta

## ADDED Requirements

### Requirement: 隐藏原文跨设备

客户端 SHALL 同步翻译隐藏原文开关。

#### Scenario: 打开设置

- **WHEN** 打开语言设置
- **THEN** 同时恢复目标与开关

#### Scenario: 切换

- **WHEN** 修改开关
- **THEN** 本地立即更新并 PATCH

#### Scenario: 失败

- **WHEN** PATCH 失败
- **THEN** 保留本地状态并提示
