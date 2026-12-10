# Spec Delta

## ADDED Requirements

### Requirement: 入群自动角色

服务器 SHALL 在成员加入时自动分配配置的角色。

#### Scenario: 邀请加入

- **WHEN** 成员通过邀请加入且配置了自动角色
- **THEN** 成员获得这些角色

#### Scenario: 发现页加入

- **WHEN** 成员通过发现页加入
- **THEN** 同样获得自动角色

#### Scenario: 非法角色

- **WHEN** PATCH 包含其它服务器或 @everyone 角色
- **THEN** 返回 404

#### Scenario: 去重与上限

- **WHEN** 提交重复角色或超过 10 个
- **THEN** 去重并限制为 10 个

#### Scenario: 空配置

- **WHEN** 未配置自动角色
- **THEN** 仅保留 @everyone
