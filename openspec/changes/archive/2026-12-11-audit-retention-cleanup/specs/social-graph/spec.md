# Spec Delta

## ADDED Requirements

### Requirement: 审计按时间清理

服务器 SHALL 支持只清理指定天数之前的审计日志。

#### Scenario: 按天数清理

- **WHEN** 管理员请求清理 30 天前
- **THEN** 删除更早日志并返回数量

#### Scenario: 新增日志

- **WHEN** 清理完成
- **THEN** 写入一条含天数与数量的审计

#### Scenario: 全量清空

- **WHEN** 未指定天数
- **THEN** 保持原有全部清空行为

#### Scenario: 权限

- **WHEN** 非所有者请求
- **THEN** 返回 403

#### Scenario: 参数边界

- **WHEN** 天数小于 1 或大于 365
- **THEN** 返回参数错误
