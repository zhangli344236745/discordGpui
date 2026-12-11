# Spec Delta

## ADDED Requirements

### Requirement: 审计清理入口

客户端 SHALL 提供按时间清理审计日志的入口。

#### Scenario: 清理 30 天

- **WHEN** 点击「清理 30 天前」
- **THEN** 调用接口并刷新审计列表

#### Scenario: 失败

- **WHEN** 清理失败
- **THEN** 显示错误提示

#### Scenario: 离线

- **WHEN** 离线演示
- **THEN** 本地移除超期条目
