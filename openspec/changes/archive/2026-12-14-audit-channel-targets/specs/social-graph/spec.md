# Spec Delta

## ADDED Requirements

### Requirement: 频道审计目标

频道与分类操作 SHALL 写入审计目标。

#### Scenario: 创建

- **WHEN** 创建分类或频道
- **THEN** target 为新对象 ID

#### Scenario: 更新

- **WHEN** 重命名分类/频道或更新主题、慢速模式
- **THEN** target 为对象 ID

#### Scenario: 删除

- **WHEN** 删除分类或频道
- **THEN** target 为删除前对象 ID
