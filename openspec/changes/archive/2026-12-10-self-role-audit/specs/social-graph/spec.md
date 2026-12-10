# Spec Delta

## ADDED Requirements

### Requirement: 自我角色审计

自我角色变更 SHALL 写入服务器审计日志。

#### Scenario: 领取

- **WHEN** 成员领取自我角色
- **THEN** 审计日志新增含角色名的领取记录

#### Scenario: 取消

- **WHEN** 成员取消自我角色
- **THEN** 审计日志新增含角色名的取消记录

#### Scenario: 幂等

- **WHEN** 重复领取已领取角色
- **THEN** 不产生重复审计
