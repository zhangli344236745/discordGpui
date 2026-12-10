# Spec Delta

## ADDED Requirements

### Requirement: 成员增长 CSV 导出

客户端 SHALL 允许导出成员增长统计。

#### Scenario: 导出内容

- **WHEN** 用户点击「导出 CSV」并选择保存位置
- **THEN** 生成含总计、每日与来源的 CSV

#### Scenario: 日期范围

- **WHEN** 当前选择 7/30/90 天
- **THEN** 导出对应范围的数据

#### Scenario: 无数据

- **WHEN** 尚无统计
- **THEN** 提示暂无可导出内容

#### Scenario: 转义

- **WHEN** 来源或日期包含逗号/引号/换行
- **THEN** 按 CSV 规则转义
