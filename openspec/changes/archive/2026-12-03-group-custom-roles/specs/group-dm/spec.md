# Spec Delta

## ADDED Requirements

### Requirement: 群组自定义角色标签

群主 SHALL 能创建和删除群组自定义角色标签，并分配给成员。

#### Scenario: 创建角色

- **WHEN** 群主输入名称并创建
- **THEN** 角色出现在群组摘要与群组信息中

#### Scenario: 分配标签

- **WHEN** 群主点击成员标签按钮
- **THEN** 标签按角色顺序循环，最后回到无标签

#### Scenario: 删除角色

- **WHEN** 群主删除角色
- **THEN** 所有成员引用被清空，列表移除

#### Scenario: 数量限制

- **WHEN** 已创建 10 个角色后再创建
- **THEN** 返回 400

#### Scenario: 越权

- **WHEN** 非群主创建/删除/分配
- **THEN** 返回 404

#### Scenario: 权限不变

- **WHEN** 成员获得自定义标签
- **THEN** 其群主/管理员/成员权限不改变
