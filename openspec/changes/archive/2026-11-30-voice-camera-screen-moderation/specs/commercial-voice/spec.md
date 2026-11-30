# Spec Delta

## MODIFIED Requirements

### Requirement: 频道语音参与者治理

频道语音参与者列表 SHALL 支持管理员静音、取消静音、关闭摄像头、停止共享与移出；操作 MUST 调用服务端治理接口并同步到所有参与者；列表 MUST 展示摄像头与屏幕共享状态；无治理权限的用户 MUST NOT 看到管理按钮。

#### Scenario: 服务器静音

- **WHEN** 管理员点击某参与者的静音按钮
- **THEN** 客户端调用治理接口 `mute`，服务端经 RoomService 静音或回退投影，广播更新

#### Scenario: 取消静音

- **WHEN** 管理员对已静音参与者点击取消静音
- **THEN** 调用 `unmute`，参与者恢复发布，列表图标更新

#### Scenario: 关闭摄像头

- **WHEN** 管理员点击某参与者的摄像头图标
- **THEN** 调用 `camera_off`，被治理端收到 `moderated` 事件并关闭摄像头

#### Scenario: 停止共享

- **WHEN** 管理员点击某参与者的共享图标
- **THEN** 调用 `screen_off`，被治理端停止共享并移除本地屏幕画面

#### Scenario: 移出参与者

- **WHEN** 管理员点击移出
- **THEN** 调用 `remove`，参与者从房间与列表移除；被移出端离开语音

#### Scenario: 操作失败

- **WHEN** 治理接口失败或无权限
- **THEN** 客户端提示错误并重新拉取参与者列表，保持与服务端一致

#### Scenario: 媒体状态展示

- **WHEN** 参与者开启摄像头或共享屏幕
- **THEN** 列表显示摄像头/共享图标

#### Scenario: 演示数据

- **WHEN** 参与者没有服务端 user_id
- **THEN** 不显示治理按钮

#### Scenario: 无权限隐藏

- **WHEN** 当前用户没有 `MANAGE_CHANNELS`
- **THEN** 列表不显示治理按钮，只展示媒体状态

#### Scenario: 权限刷新

- **WHEN** 用户加入语音或重连成功
- **THEN** 客户端拉取语音权限并据此更新按钮可见性

#### Scenario: 普通状态不误判

- **WHEN** 客户端收到不含 `moderated` 的普通语音状态事件
- **THEN** 不自动关闭本端摄像头或共享
