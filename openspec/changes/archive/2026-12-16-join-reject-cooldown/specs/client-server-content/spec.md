# Spec Delta

## ADDED Requirements

### Requirement: 拒绝理由弹层

客户端 SHALL 在拒绝加入申请时允许填写理由。

#### Scenario: 打开

- **WHEN** 在加入申请页点击「拒绝」
- **THEN** 打开拒绝理由弹层，输入框为空

#### Scenario: 提交

- **WHEN** 点击拒绝或按 Enter
- **THEN** 携带理由调用拒绝接口、刷新列表并提示

#### Scenario: 冷却提示

- **WHEN** 被拒用户再申请触发 403
- **THEN** 提示中包含冷却等待时间

#### Scenario: 取消

- **WHEN** 点击遮罩/取消
- **THEN** 关闭弹层不提交
