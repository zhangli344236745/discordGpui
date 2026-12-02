# Spec Delta

## ADDED Requirements

### Requirement: 角色拖拽排序

管理员 SHALL 能拖拽角色行调整层级；拖拽 MUST 与按钮排序共享同一套服务端校验与失败回滚。

#### Scenario: 拖拽到目标行

- **WHEN** 用户把角色 A 拖到角色 B 所在行
- **THEN** A 插入 B 的位置，顺序立即更新并提交

#### Scenario: 向上拖拽

- **WHEN** 用户把较低角色拖到较高角色行
- **THEN** 角色移动到目标位置，其他角色相对顺序保持

#### Scenario: 拖拽失败

- **WHEN** 服务端因层级边界拒绝排序
- **THEN** 客户端恢复拖拽前顺序并提示失败

#### Scenario: 顶部固定

- **WHEN** 管理员尝试通过拖拽把角色提升到高于自己的位置
- **THEN** 服务端保持顶部角色不变并返回错误

#### Scenario: 按钮回退

- **WHEN** 用户无法使用鼠标拖拽
- **THEN** 仍可通过上移/下移按钮完成同一排序
