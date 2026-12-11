# Spec Delta

## ADDED Requirements

### Requirement: 论坛标签筛选

客户端 SHALL 支持按标签筛选论坛帖子。

#### Scenario: 选择标签

- **WHEN** 点击标签 Chip
- **THEN** 只显示含该标签的帖子

#### Scenario: 全部

- **WHEN** 点击「全部」
- **THEN** 清除标签筛选

#### Scenario: 组合筛选

- **WHEN** 同时使用搜索与排序
- **THEN** 标签筛选叠加生效

#### Scenario: 标签来源

- **WHEN** 频道没有标签
- **THEN** 只显示「全部」
