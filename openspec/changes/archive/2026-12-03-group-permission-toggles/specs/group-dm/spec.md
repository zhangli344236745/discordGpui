# Spec Delta

## ADDED Requirements

### Requirement: 群组权限位

群主 SHALL 能配置管理员与普通成员的管理能力；权限位 MUST 在服务端强制生效。

#### Scenario: 禁止管理员改资料

- **WHEN** 群主关闭“管理员可修改群名与公告”
- **THEN** 管理员改名/编辑公告返回 404

#### Scenario: 禁止管理员管理成员

- **WHEN** 关闭“管理员可管理成员”
- **THEN** 管理员移除普通成员返回 404

#### Scenario: 禁止成员拉人

- **WHEN** 关闭“普通成员可添加成员”
- **THEN** 普通成员添加成员返回 404，管理员仍可添加

#### Scenario: 群主不受限

- **WHEN** 任一权限位关闭
- **THEN** 群主仍可执行对应操作

#### Scenario: 客户端开关

- **WHEN** 群主打开群组信息
- **THEN** 可切换三个权限位并看到实时结果
