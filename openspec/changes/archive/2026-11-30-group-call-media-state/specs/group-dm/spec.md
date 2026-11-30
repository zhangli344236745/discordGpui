# Spec Delta

## MODIFIED Requirements

### Requirement: 群通话参与者管理

群通话发起人与群主 SHALL 能静音或移出其他参与者；参与者 SHALL 能上报并展示麦克风、摄像头与屏幕共享状态；被移出者 MUST 收到事件并断开连接。

#### Scenario: 静音参与者

- **WHEN** 发起人或群主对某参与者静音
- **THEN** 参与者 `muted` 置为 true，广播 `GROUP_CALL_UPDATE`，被静音端自动关闭麦克风

#### Scenario: 取消静音

- **WHEN** 发起人或群主取消静音
- **THEN** `muted` 置为 false 并广播更新，参与者可重新开麦

#### Scenario: 无权限

- **WHEN** 普通成员尝试静音或移出他人
- **THEN** 返回 404，状态不变

#### Scenario: 移出参与者

- **WHEN** 发起人或群主移出某参与者
- **THEN** 该参与者 `left_at` 置位，收到 `GROUP_CALL_KICKED`，客户端断开语音并提示

#### Scenario: 移出最后一人

- **WHEN** 移出后无其他参与者
- **THEN** 通话结束并广播 `GROUP_CALL_END`

#### Scenario: 上报媒体状态

- **WHEN** 已加入成员切换麦克风、摄像头或屏幕共享
- **THEN** 客户端上报 `mic/camera/screen`，广播更新后的参与者列表

#### Scenario: 未加入上报

- **WHEN** 群成员尚未加入通话就上报状态
- **THEN** 返回 404，通话状态不变

#### Scenario: 参与者状态展示

- **WHEN** 客户端展示参与者列表
- **THEN** 闭麦显示麦克风关闭图标，开摄像头显示视频图标，共享显示「共享中」；管理员静音优先展示

#### Scenario: 加入后校准

- **WHEN** 成员发起或加入通话
- **THEN** 客户端立即上报当前麦克风/摄像头/共享状态
