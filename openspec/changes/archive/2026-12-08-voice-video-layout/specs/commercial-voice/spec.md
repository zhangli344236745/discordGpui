# Spec Delta

## ADDED Requirements

### Requirement: 视频网格自适应

系统 SHALL 根据画面数量调整语音房间的视频网格布局。

#### Scenario: 单路画面

- **WHEN** 只有 1 路视频
- **THEN** 使用单列并占满面板宽度

#### Scenario: 多路画面

- **WHEN** 画面增加到 2–4 路或 5–9 路
- **THEN** 分别切换为 2 列或 3 列，单格高度相应缩小

#### Scenario: 超出展示上限

- **WHEN** 画面超过 9 路
- **THEN** 展示前 9 路并提示剩余数量

#### Scenario: 聚焦隐藏平铺

- **WHEN** 某路画面被聚焦
- **THEN** 平铺网格隐藏，只显示聚焦画面

### Requirement: 聚焦画面全屏

系统 SHALL 支持将聚焦画面扩展为覆盖应用窗口的全屏视图。

#### Scenario: 进入全屏

- **WHEN** 已聚焦画面且用户按 `F` 或点击「全屏」
- **THEN** 聚焦画面覆盖整个应用窗口

#### Scenario: 退出全屏

- **WHEN** 用户按 `Esc`、再次按 `F` 或点击「还原」
- **THEN** 返回正常布局

#### Scenario: 目标消失

- **WHEN** 聚焦参与者离开或关闭画面
- **THEN** 自动退出全屏并清理聚焦

#### Scenario: 屏幕共享全屏

- **WHEN** 聚焦的是屏幕共享
- **THEN** 全屏画面按等比完整显示，不裁切

### Requirement: 聚焦画中画

系统 SHALL 在聚焦远端画面时显示本端摄像头画中画。

#### Scenario: 显示画中画

- **WHEN** 聚焦远端画面且本端摄像头已开启
- **THEN** 右下角显示本端摄像头预览

#### Scenario: 切换聚焦

- **WHEN** 用户点击画中画
- **THEN** 聚焦切换到本端摄像头

#### Scenario: 不重复显示

- **WHEN** 聚焦的正是本端摄像头
- **THEN** 不再叠加画中画

#### Scenario: 全屏画中画

- **WHEN** 处于全屏且聚焦远端画面
- **THEN** 全屏层同样显示本端画中画
