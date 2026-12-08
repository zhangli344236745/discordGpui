# Spec Delta

## ADDED Requirements

### Requirement: SLA 与运营数据导出

支持页与运营看板 SHALL 支持导出汇报数据。

#### Scenario: SLA CSV

- **WHEN** 点击「导出 CSV」
- **THEN** 组件与每日可用率复制为 CSV

#### Scenario: 服务周报

- **WHEN** 点击「复制周报」
- **THEN** Markdown 周报包含窗口、组件可用率与每日数据

#### Scenario: 运营 CSV

- **WHEN** 在运营看板点击「导出 CSV」
- **THEN** 指标、每日趋势与 Top 服务器复制为 CSV

#### Scenario: 无数据

- **WHEN** 尚未加载数据
- **THEN** 提示暂无可导出数据，不复制空内容

#### Scenario: 无采样

- **WHEN** SLA 组件没有采样
- **THEN** 导出/周报标注暂无采样
