# Spec Delta

## ADDED Requirements

### Requirement: 成员加入信息展示

客户端 SHALL 使用服务端加入元数据显示成员加入时间与排序。

#### Scenario: 加入时间

- **WHEN** 展示成员
- **THEN** 使用真实加入分钟数生成标签

#### Scenario: 最近加入

- **WHEN** 选择最近加入排序
- **THEN** 按服务端加入顺序倒序排列

#### Scenario: 旧数据

- **WHEN** 成员缺少字段
- **THEN** 默认分钟与顺序为 0，不报错
