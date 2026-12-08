# Spec Delta

## ADDED Requirements

### Requirement: SLA 降级通知

系统 SHALL 在服务整体降级与恢复时通知平台管理员。

#### Scenario: 开始降级

- **WHEN** 采样从 operational 变为 degraded
- **THEN** 创建降级事件并通知平台管理员

#### Scenario: 持续降级

- **WHEN** 状态仍为 degraded
- **THEN** 不重复创建事件或通知

#### Scenario: 恢复

- **WHEN** 状态恢复 operational
- **THEN** 关闭事件并发送恢复通知

#### Scenario: 持续时间

- **WHEN** 降级恢复
- **THEN** 事件记录结束时间与持续分钟

#### Scenario: 事件查询

- **WHEN** 请求 SLA
- **THEN** 返回最近 20 条降级事件

#### Scenario: 客户端展示

- **WHEN** 打开支持页
- **THEN** 显示最近 5 次降级、进行中状态与时长
