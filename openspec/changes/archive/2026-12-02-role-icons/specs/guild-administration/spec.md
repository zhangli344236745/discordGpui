# Spec Delta

## ADDED Requirements

### Requirement: 角色图标

角色 SHALL 支持 emoji 或短文本图标；图标 MUST 在角色列表与成员分组中展示。

#### Scenario: 创建带图标角色

- **WHEN** 管理员创建角色并提交图标
- **THEN** 角色列表、成员分组与 ROLE_CREATE 事件携带该图标

#### Scenario: 修改图标

- **WHEN** 管理员修改角色图标
- **THEN** 角色列表与成员分组立即刷新为新的图标

#### Scenario: 清空图标

- **WHEN** 管理员提交空图标
- **THEN** 图标被清除，列表回退到颜色圆点

#### Scenario: 长度限制

- **WHEN** 图标超过 32 字符
- **THEN** 返回校验错误

#### Scenario: @everyone

- **WHEN** 管理员为 @everyone 设置图标
- **THEN** 图标生效，但角色仍不可删除且位置保持最低
