# Spec Delta

## ADDED Requirements

### Requirement: 服务可用率与 SLA 报表

系统 SHALL 保存健康采样并计算可用率。

#### Scenario: 定期采样

- **WHEN** 后台任务运行
- **THEN** 每个组件按固定间隔写入采样状态

#### Scenario: 可用率

- **WHEN** 请求近 30 天 SLA
- **THEN** 返回每组件检查数、可用率与最近状态

#### Scenario: 降级次数

- **WHEN** 组件从正常变为降级
- **THEN** 计入一次 incident

#### Scenario: 每日趋势

- **WHEN** 请求 SLA
- **THEN** 返回从窗口起始日补齐的每日可用率

#### Scenario: 无数据

- **WHEN** 组件没有采样
- **THEN** 返回 checks=0 且客户端显示暂无采样

#### Scenario: 保留期

- **WHEN** 采样超过 90 天
- **THEN** 后台清理旧数据
