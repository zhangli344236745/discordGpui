# Spec Delta

## ADDED Requirements

### Requirement: 资料卡加入时间

客户端 SHALL 在成员资料卡显示加入服务器时长。

#### Scenario: 成员

- **WHEN** 打开当前服务器成员资料卡
- **THEN** 显示加入时长

#### Scenario: 非成员

- **WHEN** 目标不是当前服务器成员
- **THEN** 不显示加入时长

#### Scenario: 英文

- **WHEN** 语言为英文
- **THEN** 显示英文加入时长
