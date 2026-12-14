# Spec Delta

## ADDED Requirements

### Requirement: 资料卡好友备注

客户端 SHALL 在好友资料卡展示并可编辑备注。

#### Scenario: 展示

- **WHEN** 打开好友资料卡
- **THEN** 展示备注或「仅自己可见」占位

#### Scenario: 编辑

- **WHEN** 点击添加/编辑备注
- **THEN** 弹层预填当前备注，Enter 或保存提交

#### Scenario: 清除

- **WHEN** 保存空备注
- **THEN** 备注被清除

#### Scenario: 失败

- **WHEN** 保存失败
- **THEN** 回滚本地备注并显示错误

#### Scenario: 离线

- **WHEN** 离线修改备注
- **THEN** 保留在本地快照

#### Scenario: 多端

- **WHEN** 收到 `FRIEND_NOTE_UPDATE`
- **THEN** 重新拉取备注
