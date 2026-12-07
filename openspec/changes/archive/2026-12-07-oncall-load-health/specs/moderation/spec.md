# Spec Delta

## ADDED Requirements

### Requirement: 值班负载预警

系统 SHALL 对未来值班覆盖与负载给出预警。

#### Scenario: 无人值班

- **WHEN** 时间窗内存在没有轮班且无兜底值班人的区间
- **THEN** 返回 `gap` 预警与空档列表

#### Scenario: 兜底覆盖

- **WHEN** 设置了兜底值班人
- **THEN** 覆盖率按 100% 计算，不产生 gap 预警

#### Scenario: 单人过载

- **WHEN** 多名成员参与且一人承担 ≥60% 时长
- **THEN** 返回 `overload` 预警

#### Scenario: 长班次

- **WHEN** 单个轮班超过 12 小时
- **THEN** 返回 `long_shift` 预警

#### Scenario: 客户端展示

- **WHEN** 打开值班统计
- **THEN** 显示覆盖率、空档时长与预警列表
