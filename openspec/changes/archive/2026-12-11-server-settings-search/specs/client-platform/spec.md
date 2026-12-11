# Spec Delta

## ADDED Requirements

### Requirement: 服务器设置搜索

客户端 SHALL 允许搜索服务器设置分类。

#### Scenario: 中文匹配

- **WHEN** 输入中文分类关键词
- **THEN** 只显示匹配分类

#### Scenario: 英文匹配

- **WHEN** 语言为英文且输入英文关键词
- **THEN** 匹配英文分类名

#### Scenario: 无匹配

- **WHEN** 没有分类匹配
- **THEN** 显示「没有匹配的设置」

#### Scenario: 清空

- **WHEN** 清空搜索
- **THEN** 恢复全部分类
