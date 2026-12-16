# Spec Delta

## ADDED Requirements

### Requirement: 入群问题交互

客户端 SHALL 支持设置入群问题并在加入前回答。

#### Scenario: 设置问题

- **WHEN** 在服务器概览填写问题并保存
- **THEN** 乐观更新并同步服务端，失败回滚提示

#### Scenario: 发现页回答

- **WHEN** 加入带问题的审批服务器
- **THEN** 弹出回答弹层，提交后携带回答申请加入

#### Scenario: 无问题

- **WHEN** 服务器未设置问题
- **THEN** 保持原直接加入流程

#### Scenario: 查看回答

- **WHEN** 管理员查看加入申请
- **THEN** 显示问题与回答，未回答显示占位
