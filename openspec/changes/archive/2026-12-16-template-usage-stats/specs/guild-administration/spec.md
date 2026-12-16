# Spec Delta

## ADDED Requirements

### Requirement: 模板使用统计

服务端 SHALL 记录模板使用并提供统计。

#### Scenario: 记录使用

- **WHEN** 用模板码创建服务器或把模板合并到服务器
- **THEN** 写入一条使用记录（create/apply）

#### Scenario: 统计接口

- **WHEN** 管理员请求模板统计
- **THEN** 返回总使用、近 30 天与每模板明细及最近使用时间

#### Scenario: 权限

- **WHEN** 无 `MANAGE_SERVER` 请求统计
- **THEN** 返回 403

#### Scenario: 近 30 天

- **WHEN** 使用记录早于 30 天
- **THEN** 计入总使用但不计入近 30 天
