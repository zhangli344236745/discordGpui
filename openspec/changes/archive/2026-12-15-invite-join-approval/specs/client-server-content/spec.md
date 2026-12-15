# Spec Delta

## ADDED Requirements

### Requirement: 邀请待审批提示

客户端 SHALL 在邀请加入返回 pending 时提示等待审批。

#### Scenario: 接受邀请

- **WHEN** 服务端返回 pending
- **THEN** 提示已提交加入申请且不跳转/不刷新成员结构

#### Scenario: 正常加入

- **WHEN** 服务端返回 server
- **THEN** 保持原有加入成功流程
