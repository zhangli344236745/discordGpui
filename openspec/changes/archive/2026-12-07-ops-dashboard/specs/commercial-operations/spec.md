# Spec Delta

## ADDED Requirements

### Requirement: 运营数据看板

平台管理员 SHALL 查看运营总览。

#### Scenario: 用户指标

- **WHEN** 请求近 7 天总览
- **THEN** 返回总用户、新增用户与活跃用户

#### Scenario: 消息趋势

- **WHEN** 请求总览
- **THEN** 返回每日消息数与活跃用户，空日期补 0

#### Scenario: 服务器与举报

- **WHEN** 请求总览
- **THEN** 返回服务器总数、公开服务器数与待处理举报

#### Scenario: 存储

- **WHEN** 请求总览
- **THEN** 返回附件存储总字节

#### Scenario: Top 服务器

- **WHEN** 请求总览
- **THEN** 返回消息量前 10 服务器

#### Scenario: 权限

- **WHEN** 非平台管理员请求
- **THEN** 返回 403

#### Scenario: 时间窗

- **WHEN** 请求 `days=0` 或大于 90
- **THEN** 返回 422
