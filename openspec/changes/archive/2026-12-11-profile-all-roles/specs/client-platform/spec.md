# Spec Delta

## ADDED Requirements

### Requirement: 资料卡全部角色

客户端 SHALL 在资料卡展示成员全部角色。

#### Scenario: 多角色

- **WHEN** 成员拥有多个角色
- **THEN** 资料卡显示全部角色 Chip

#### Scenario: 无角色

- **WHEN** 成员没有额外角色
- **THEN** 回退显示「成员」

#### Scenario: 旧快照

- **WHEN** 快照缺少角色列表
- **THEN** 使用主角色或「成员」

#### Scenario: 资料卡

- **WHEN** 打开成员资料卡
- **THEN** 角色 Chip 可换行布局
