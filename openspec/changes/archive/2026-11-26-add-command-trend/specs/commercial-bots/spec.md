# Spec Delta

## ADDED Requirements

### Requirement: 命令用量趋势

系统 SHALL 按天返回斜杠命令的调用趋势，并在管理页以迷你柱状图展示；趋势范围 MUST 与统计范围一致。

#### Scenario: 全部范围

- **WHEN** 统计范围是「全部」
- **THEN** 趋势包含最近 14 天（含今天），每天一个点，零填充

#### Scenario: 近 7 天 / 近 30 天

- **WHEN** 用户选择「近 7 天」或「近 30 天」
- **THEN** 趋势点数分别为 7 / 30，且只统计对应时间段内的调用

#### Scenario: 有调用

- **WHEN** 最近一天有 3 次调用、其余为 0
- **THEN** 最后一根柱子最高，并显示「峰值 3」

#### Scenario: 无调用

- **WHEN** 范围内没有任何调用
- **THEN** 显示平坦的占位柱与「暂无调用」，不绘制误导性峰值

#### Scenario: 日期格式

- **WHEN** 客户端解析趋势点
- **THEN** `date` 为 `YYYY-MM-DD`，最后一点是今天
