# Spec Delta

## ADDED Requirements

### Requirement: 自我分配角色

服务器 SHALL 允许成员领取管理员开放的角色。

#### Scenario: 可领取列表

- **WHEN** 成员请求自我角色
- **THEN** 返回开放角色及当前领取状态

#### Scenario: 领取

- **WHEN** 成员领取开放角色
- **THEN** 写入成员角色并幂等

#### Scenario: 取消

- **WHEN** 成员取消领取
- **THEN** 删除成员角色

#### Scenario: 非开放角色

- **WHEN** 成员尝试领取未开放角色
- **THEN** 返回 404

#### Scenario: 配置上限

- **WHEN** 管理员配置超过 10 个或非法角色
- **THEN** 去重并拒绝非法角色
