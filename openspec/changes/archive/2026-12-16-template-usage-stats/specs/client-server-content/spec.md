# Spec Delta

## ADDED Requirements

### Requirement: 模板统计展示

客户端 SHALL 在服务器模板页展示使用统计。

#### Scenario: 汇总

- **WHEN** 打开服务器模板页
- **THEN** 显示总使用次数与近 30 天次数

#### Scenario: 单模板

- **WHEN** 展开模板列表
- **THEN** 每个模板显示近 30 天次数与最近使用时间

#### Scenario: 无记录

- **WHEN** 模板从未使用
- **THEN** 显示「暂无使用记录」

#### Scenario: 统计失败

- **WHEN** 统计接口失败
- **THEN** 模板列表仍正常展示
