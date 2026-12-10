# Spec Delta

## ADDED Requirements

### Requirement: 成员最近加入排序

客户端 SHALL 支持按最近加入查看成员。

#### Scenario: 切换排序

- **WHEN** 管理员选择「最近加入」
- **THEN** 成员按加入顺序倒序排列

#### Scenario: 组合筛选

- **WHEN** 同时存在搜索或角色筛选
- **THEN** 在筛选结果上应用排序

#### Scenario: 默认排序

- **WHEN** 选择「默认排序」
- **THEN** 恢复原有顺序

#### Scenario: 旧快照

- **WHEN** 快照缺少加入顺序字段
- **THEN** 默认按 0 处理，不报错

#### Scenario: 英文

- **WHEN** 语言为英文
- **THEN** 排序标签显示英文
