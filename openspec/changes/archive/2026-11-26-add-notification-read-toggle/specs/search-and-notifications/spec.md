# Spec Delta

## ADDED Requirements

### Requirement: 通知单条已读与未读切换

系统 SHALL 允许用户把单条通知在已读与未读之间切换，并把状态同步到其它设备；未读操作 MUST 只影响调用者自己的通知。

#### Scenario: 标为未读

- **WHEN** 用户点击某条已读通知右侧的「标为未读」
- **THEN** 该通知恢复未读圆点与角标，客户端调用 `POST /notifications/unread` 并刷新服务端状态

#### Scenario: 恢复已读

- **WHEN** 用户点击未读通知（或以后提供单条已读按钮）
- **THEN** 调用 `POST /notifications/read`，该通知从未读计数中移除

#### Scenario: 多端同步

- **WHEN** 一台设备把通知标为未读
- **THEN** 同一账号的其它在线设备收到 `NOTIFICATION_UPDATE` 后刷新收件箱，未读角标一致

#### Scenario: 越权

- **WHEN** 用户提交不属于自己的通知 id
- **THEN** 系统忽略这些 id，不修改他人通知

#### Scenario: 不误跳转

- **WHEN** 用户点击「标为未读」
- **THEN** 只切换已读状态，不进入通知对应的频道或私信
