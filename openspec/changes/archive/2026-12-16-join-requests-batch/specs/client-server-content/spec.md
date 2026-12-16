# Spec Delta

## ADDED Requirements

### Requirement: 全部通过加入申请

客户端 SHALL 在加入申请页提供全部通过操作。

#### Scenario: 显示

- **WHEN** 待处理申请多于 1 条
- **THEN** 显示「全部通过」

#### Scenario: 执行

- **WHEN** 点击「全部通过」
- **THEN** 批量通过当前待处理申请并显示通过数量

#### Scenario: 刷新

- **WHEN** 批量处理成功
- **THEN** 刷新服务器结构、申请列表与角标

#### Scenario: 失败

- **WHEN** 请求失败
- **THEN** 显示批量处理失败提示
