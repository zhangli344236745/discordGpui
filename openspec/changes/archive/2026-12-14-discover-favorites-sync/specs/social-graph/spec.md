# Spec Delta

## ADDED Requirements

### Requirement: 发现页收藏同步

服务端 SHALL 按用户保存发现页收藏。

#### Scenario: 列表

- **WHEN** 用户请求收藏
- **THEN** 返回按收藏时间倒序的服务器 ID

#### Scenario: 新增

- **WHEN** 用户收藏已存在服务器
- **THEN** 幂等保存

#### Scenario: 删除

- **WHEN** 用户取消收藏
- **THEN** 删除记录，不存在时也返回成功

#### Scenario: 不存在服务器

- **WHEN** 收藏不存在的服务器
- **THEN** 返回 404
