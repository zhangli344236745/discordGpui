# Spec Delta

## ADDED Requirements

### Requirement: 用户设置搜索

客户端 SHALL 允许搜索用户设置分类。

#### Scenario: 匹配

- **WHEN** 输入当前语言分类关键词
- **THEN** 只显示匹配分类

#### Scenario: 无匹配

- **WHEN** 没有分类匹配
- **THEN** 显示「没有匹配的设置」

#### Scenario: 清空

- **WHEN** 清空搜索
- **THEN** 恢复全部分类

#### Scenario: 管理员分类

- **WHEN** 非管理员查看
- **THEN** 管理员分类仍被隐藏
