# Spec Delta

## ADDED Requirements

### Requirement: 角色层级排序

管理员 SHALL 能调整角色层级顺序；排序 MUST 遵守操作者的最高角色边界，`@everyone` MUST 保持最低。

#### Scenario: 群主重排

- **WHEN** 群主提交完整角色顺序
- **THEN** 角色 position 按新顺序连续重排，列表按新层级返回

#### Scenario: 管理员边界

- **WHEN** 最高角色 position 为 5 的管理员提交排序
- **THEN** position ≥ 5 的角色保持原位，只有更低角色被重排

#### Scenario: 缺少角色

- **WHEN** 请求未包含全部可移动角色
- **THEN** 返回 400，任何 position 不变

#### Scenario: 没有任何可移动角色

- **WHEN** 操作者最高角色为 0 或不存在可管理角色
- **THEN** 返回 403

#### Scenario: @everyone

- **WHEN** 任何排序请求完成
- **THEN** `@everyone` position 仍为 0

#### Scenario: 客户端顺序

- **WHEN** 用户打开角色设置
- **THEN** 角色按 position 降序展示，而不是按名称排序

#### Scenario: 上移下移

- **WHEN** 用户点击角色行上移或下移
- **THEN** 本地顺序立即变化并提交；失败时回滚并提示

#### Scenario: 成功刷新

- **WHEN** 排序提交成功
- **THEN** 客户端重新拉取角色与成员权限，成员分组顺序同步更新
