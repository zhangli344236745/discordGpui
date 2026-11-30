# Spec Delta

## ADDED Requirements

### Requirement: 群通话画面与控制

群聊存在进行中通话时 SHALL 显示通话浮窗；已连接 MUST 提供麦克风、摄像头（视频）、屏幕共享、离开与结束（权限内）。

#### Scenario: 视频宫格

- **WHEN** 视频通话已连接且有多路画面
- **THEN** 最多 6 路按 2 列展示，超出显示剩余数量

#### Scenario: 无画面

- **WHEN** 通话中暂无视频帧
- **THEN** 显示参与者头像列表

#### Scenario: 未加入

- **WHEN** 群内有通话但本端未加入
- **THEN** 浮窗显示参与者与「加入通话」，不显示通话控制

#### Scenario: 摄像头/屏幕

- **WHEN** 用户点击摄像头或共享
- **THEN** 引擎相应开关切换，摄像头关闭时移除本地画面

#### Scenario: 结束权限

- **WHEN** 非发起人且非群主
- **THEN** 不显示「结束」，仅可离开
