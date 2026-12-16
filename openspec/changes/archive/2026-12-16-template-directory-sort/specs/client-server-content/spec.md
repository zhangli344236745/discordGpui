# Spec Delta

## ADDED Requirements

### Requirement: 模板目录排序切换

客户端 SHALL 在探索页模板目录支持排序切换。

#### Scenario: 切换最新

- **WHEN** 点击「最新」
- **THEN** 清空旧列表并按 recent 重新拉取

#### Scenario: 切换热门

- **WHEN** 点击「热门」
- **THEN** 按 popular 重新拉取

#### Scenario: 趋势标签

- **WHEN** 模板页显示趋势图
- **THEN** 柱状图下方显示近 14 天起止日期
