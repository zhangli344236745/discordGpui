# Spec Delta

## ADDED Requirements

### Requirement: 模板趋势柱状图

客户端 SHALL 在模板页展示 14 天使用趋势。

#### Scenario: 有使用记录

- **WHEN** 总使用次数大于 0
- **THEN** 显示 14 根高度按次数归一化的柱子

#### Scenario: 无使用日

- **WHEN** 某天没有使用
- **THEN** 该日显示灰色基线柱

#### Scenario: 无任何使用

- **WHEN** 总使用次数为 0
- **THEN** 不显示趋势图
