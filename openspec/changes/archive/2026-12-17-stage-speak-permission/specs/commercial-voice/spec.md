# Spec Delta

## ADDED Requirements

### Requirement: Stage 发言权限与主持管理

系统 SHALL 通过 `REQUEST_TO_SPEAK` 控制上麦申请，并允许 Stage 主持人管理发言席位。

#### Scenario: 默认允许申请

- **WHEN** 普通听众未配置额外权限
- **THEN** 因 `REQUEST_TO_SPEAK` 在基线中，仍可提交上麦申请

#### Scenario: 权限拒绝

- **WHEN** 角色或频道覆盖拒绝 `REQUEST_TO_SPEAK`
- **THEN** 该成员申请上麦返回 403

#### Scenario: 已在发言席位

- **WHEN** 已是发言者的成员再次申请
- **THEN** 幂等返回 204

#### Scenario: 主持人调整席位

- **WHEN** Stage 发起人对听众/申请人调用席位接口
- **THEN** 可邀请为发言者（解除静音）或降为听众/拒绝（重新静音）

#### Scenario: 管理员调整

- **WHEN** 拥有 `MANAGE_CHANNELS` 的非发起人调整席位
- **THEN** 操作同样成功

#### Scenario: 客户端主持按钮

- **WHEN** Stage 发起人查看 Stage 页面
- **THEN** 听众显示「邀请发言」，其他发言人显示「降为听众」，上麦申请显示「允许发言」与「拒绝」

#### Scenario: 操作失败提示

- **WHEN** 申请或调整席位请求失败
- **THEN** 页面显示服务端错误并刷新 Stage 状态
