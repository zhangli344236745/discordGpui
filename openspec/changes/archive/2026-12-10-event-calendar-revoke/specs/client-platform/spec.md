# Spec Delta

## ADDED Requirements

### Requirement: 撤销活动订阅

客户端 SHALL 允许撤销服务器活动日历订阅。

#### Scenario: 撤销成功

- **WHEN** 用户点击「撤销订阅」
- **THEN** 客户端调用撤销接口并提示链接已失效

#### Scenario: 旧链接

- **WHEN** 撤销完成
- **THEN** 旧订阅链接请求返回 404

#### Scenario: 离线

- **WHEN** 客户端处于离线模式
- **THEN** 提示无法撤销订阅链接
