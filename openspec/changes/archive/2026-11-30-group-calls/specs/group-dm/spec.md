# Spec Delta

## ADDED Requirements

### Requirement: 群组通话

系统 SHALL 支持群组语音/视频通话：成员可发起、加入、离开，发起人或群主可结束；同一群最多一个进行中通话。

#### Scenario: 发起通话

- **WHEN** 成员在群内点击语音/视频
- **THEN** 创建 active 通话、本人加入，其他成员收到 `GROUP_CALL_START` 与参与者列表

#### Scenario: 加入通话

- **WHEN** 其他成员点击加入
- **THEN** 返回 LiveKit token，参与者增加并广播更新

#### Scenario: 离开

- **WHEN** 成员离开
- **THEN** 从参与者移除；若无人剩余则通话结束并广播 END

#### Scenario: 结束权限

- **WHEN** 非发起人且非群主尝试结束
- **THEN** 返回 404

#### Scenario: 状态校准

- **WHEN** 打开群聊
- **THEN** 查询当前 active 通话并显示参与人数；无通话显示发起按钮
