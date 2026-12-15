# Spec Delta

## ADDED Requirements

### Requirement: 邀请加入审批

服务端 SHALL 对开启审批服务器的邀请加入走申请流程。

#### Scenario: 待审批

- **WHEN** 用户接受开启审批服务器的邀请且不是成员
- **THEN** 创建/复用加入申请并返回 pending

#### Scenario: 重复接受

- **WHEN** 同一用户再次接受同一邀请
- **THEN** 返回同一条申请且不预扣次数

#### Scenario: 通过

- **WHEN** 管理员通过申请
- **THEN** 用户入群、邀请次数 +1 并写入使用记录

#### Scenario: 拒绝

- **WHEN** 管理员拒绝申请
- **THEN** 不消耗邀请次数

#### Scenario: 未开启审批

- **WHEN** 服务器未开启 join_approval
- **THEN** 保持立即加入流程
