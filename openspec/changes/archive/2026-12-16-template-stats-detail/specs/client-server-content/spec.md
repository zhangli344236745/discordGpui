# Spec Delta

## ADDED Requirements

### Requirement: 模板统计明细展示

客户端 SHALL 在模板页展示创建/应用次数与 Top 使用者。

#### Scenario: 有使用

- **WHEN** 总使用次数大于 0
- **THEN** 显示创建 X 次 · 应用 Y 次 · 常用使用者前 3 位

#### Scenario: 无使用

- **WHEN** 总使用次数为 0
- **THEN** 不显示明细行
