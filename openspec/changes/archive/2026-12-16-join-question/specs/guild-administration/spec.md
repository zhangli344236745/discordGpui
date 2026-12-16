# Spec Delta

## ADDED Requirements

### Requirement: 入群问题

服务端 SHALL 支持服务器设置入群问题并由申请人回答。

#### Scenario: 设置问题

- **WHEN** 管理员 PATCH `join_question`
- **THEN** 去除首尾空白并保存（≤200 字）

#### Scenario: 发现页申请

- **WHEN** 开启审批且服务器有问题，用户带 `answer` 加入
- **THEN** 申请记录问题快照与回答

#### Scenario: 重复申请

- **WHEN** 用户再次申请
- **THEN** 更新问题快照与回答

#### Scenario: 邀请申请

- **WHEN** 用户通过邀请申请加入
- **THEN** 记录问题快照，回答为空

#### Scenario: 管理列表

- **WHEN** 管理员分页查看申请
- **THEN** 每条返回 `question` 与 `answer`
