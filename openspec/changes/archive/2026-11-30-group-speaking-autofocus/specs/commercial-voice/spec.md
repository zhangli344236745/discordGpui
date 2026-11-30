# Spec Delta

## ADDED Requirements

### Requirement: 群通话发言与共享聚焦

群通话参与者列表 SHALL 高亮正在发言的成员；远端首次开始屏幕共享且当前无聚焦时，客户端 MUST 自动聚焦该画面。

#### Scenario: 发言高亮

- **WHEN** `active_speakers` 包含某参与者
- **THEN** 参与者列表对应行显示高亮背景与主文字色

#### Scenario: 自动聚焦共享

- **WHEN** 群通话首次收到远端屏幕共享帧且当前没有聚焦画面
- **THEN** 自动切换到该共享的聚焦视图

#### Scenario: 不打断已有聚焦

- **WHEN** 用户已聚焦其他画面时收到新的共享首帧
- **THEN** 保持当前聚焦不变

#### Scenario: 还原后不重复聚焦

- **WHEN** 用户手动还原自动聚焦的共享画面
- **THEN** 同一路共享不会再次自动聚焦
