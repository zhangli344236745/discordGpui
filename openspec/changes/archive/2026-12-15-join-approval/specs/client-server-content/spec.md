# Spec Delta

## ADDED Requirements

### Requirement: 加入申请设置

客户端 SHALL 提供加入审批开关与申请处理页。

#### Scenario: 概览开关

- **WHEN** 在服务器概览切换「加入需要审批」
- **THEN** 保存并同步；失败回滚并提示

#### Scenario: 申请列表

- **WHEN** 打开「加入申请」
- **THEN** 展示待处理申请的用户与时间

#### Scenario: 通过/拒绝

- **WHEN** 点击通过或拒绝
- **THEN** 调用接口、刷新列表并提示结果

#### Scenario: 待审批加入

- **WHEN** 在探索页加入需要审批的服务器
- **THEN** 提示等待管理员审批且不跳转欢迎页
