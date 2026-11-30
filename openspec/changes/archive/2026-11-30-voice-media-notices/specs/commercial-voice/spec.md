# Spec Delta

## ADDED Requirements

### Requirement: 频道内媒体状态提示

频道语音 SHALL 在远端开始共享屏幕时提示并自动展开语音房间；停止共享与开启摄像头 SHALL 给出状态提示；语音房间 MUST 展示共享与摄像头聚合数量。

#### Scenario: 开始共享

- **WHEN** 远端参与者的 `screen` 从 false 变为 true
- **THEN** 显示「X 开始共享屏幕」并展开语音房间

#### Scenario: 停止共享

- **WHEN** 远端参与者的 `screen` 从 true 变为 false
- **THEN** 显示「X 停止了共享」

#### Scenario: 开启摄像头

- **WHEN** 远端参与者的 `camera` 从 false 变为 true
- **THEN** 显示「X 开启了摄像头」

#### Scenario: 首次快照

- **WHEN** 客户端刚加入房间收到首次参与者快照
- **THEN** 不因已有共享/摄像头状态触发变化提示

#### Scenario: 聚合状态

- **WHEN** 房间内有人共享或开启摄像头
- **THEN** 标题下显示「共享 N」「摄像头 N」，并包含本端状态
