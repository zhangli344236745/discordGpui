# Spec Delta

## ADDED Requirements

### Requirement: 成员增长统计

服务器 SHALL 记录成员加入/离开并提供管理员统计。

#### Scenario: 加入事件

- **WHEN** 成员通过创建、邀请或发现页加入
- **THEN** 写入含来源的 join 事件

#### Scenario: 离开事件

- **WHEN** 成员主动离开服务器
- **THEN** 写入 leave 事件

#### Scenario: 统计接口

- **WHEN** 管理员请求近 N 天成员增长
- **THEN** 返回加入、离开、净增、每日趋势与来源排行

#### Scenario: 权限

- **WHEN** 非管理员请求
- **THEN** 返回 403

#### Scenario: 空数据

- **WHEN** 期间没有事件
- **THEN** 返回 0 与空列表
