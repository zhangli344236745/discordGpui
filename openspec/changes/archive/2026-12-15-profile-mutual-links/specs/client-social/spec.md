# Spec Delta

## ADDED Requirements

### Requirement: 共同关系跳转

客户端 SHALL 允许从资料卡共同关系跳转。

#### Scenario: 共同服务器

- **WHEN** 点击共同服务器芯片
- **THEN** 切换到该服务器并关闭资料卡

#### Scenario: 共同好友

- **WHEN** 点击共同好友芯片
- **THEN** 打开对方资料卡

#### Scenario: 共同私信

- **WHEN** 展示共同私信数量
- **THEN** 继续保持只读

#### Scenario: 目标不存在

- **WHEN** 本地找不到对应服务器/好友
- **THEN** 点击无副作用
