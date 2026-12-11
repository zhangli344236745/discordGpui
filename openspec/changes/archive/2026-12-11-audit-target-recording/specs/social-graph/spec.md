# Spec Delta

## ADDED Requirements

### Requirement: 审计目标记录

审计条目 SHALL 在关键操作中记录关联目标 ID。

#### Scenario: 角色操作

- **WHEN** 创建/更新/删除角色或授予角色
- **THEN** 审计 target 为对应角色或成员 ID

#### Scenario: 成员操作

- **WHEN** 修改昵称、禁言、踢出、封禁或解封
- **THEN** 审计 target 为成员 ID

#### Scenario: 自我角色

- **WHEN** 领取或取消自我角色
- **THEN** 审计 target 为角色 ID

#### Scenario: 兼容

- **WHEN** 操作没有关联目标
- **THEN** target 为空字符串
