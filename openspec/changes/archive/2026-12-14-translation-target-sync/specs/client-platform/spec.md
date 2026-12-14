# Spec Delta

## ADDED Requirements

### Requirement: 翻译目标跨设备

客户端 SHALL 从服务端同步翻译目标语言。

#### Scenario: 打开设置

- **WHEN** 打开语言设置
- **THEN** 拉取服务端值并更新本地

#### Scenario: 修改

- **WHEN** 选择目标语言
- **THEN** 本地立即更新并异步 PATCH

#### Scenario: 失败

- **WHEN** PATCH 失败
- **THEN** 保留本地值并显示提示
