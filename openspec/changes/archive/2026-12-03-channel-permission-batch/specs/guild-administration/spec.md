# Spec Delta

## ADDED Requirements

### Requirement: 频道权限批量应用

管理员 SHALL 能把一组频道权限覆盖一次应用到多个频道。

#### Scenario: 批量应用到两个频道

- **WHEN** 管理员选择两个频道并应用当前角色的六项设置
- **THEN** 两个频道都写入相同覆盖

#### Scenario: 目标频道无权限

- **WHEN** 选择的目标频道缺少 `MANAGE_CHANNELS`
- **THEN** 返回 403，所有频道均不修改

#### Scenario: 无效频道

- **WHEN** 提交不属于该服务器的频道 ID
- **THEN** 返回 400

#### Scenario: 空选择

- **WHEN** 客户端未选择任何频道就点应用
- **THEN** 提示先选择频道，不发送请求

#### Scenario: 成功后清理

- **WHEN** 批量应用成功
- **THEN** 关闭频道选择、清空已选并刷新当前覆盖
