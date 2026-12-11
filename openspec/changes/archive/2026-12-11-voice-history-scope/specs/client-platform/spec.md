# Spec Delta

## ADDED Requirements

### Requirement: 语音记录范围

客户端 SHALL 支持查看当前频道或全部频道语音记录。

#### Scenario: 当前频道

- **WHEN** 选择「当前频道」
- **THEN** 只显示当前服务器/频道记录

#### Scenario: 全部频道

- **WHEN** 选择「全部频道」
- **THEN** 显示所有服务器/频道记录并按时间倒序

#### Scenario: 时间筛选

- **WHEN** 已选择时间范围
- **THEN** 在范围结果内继续过滤

#### Scenario: 进行中

- **WHEN** 当前正在语音频道
- **THEN** 进行中条目仍只显示当前频道
