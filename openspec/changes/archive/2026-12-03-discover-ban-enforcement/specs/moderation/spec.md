# Spec Delta

## ADDED Requirements

### Requirement: 发现页加入遵守封禁

公开服务器发现页加入 SHALL 与邀请加入一致地执行封禁检查。

#### Scenario: 被封禁用户

- **WHEN** 被封禁用户请求通过发现页加入
- **THEN** 返回 403，不创建成员关系

#### Scenario: 未封禁用户

- **WHEN** 未封禁用户通过发现页加入
- **THEN** 正常加入并触发欢迎流程

#### Scenario: 历史成员

- **WHEN** 用户已有成员关系但处于封禁状态
- **THEN** 仍然拒绝加入流程
