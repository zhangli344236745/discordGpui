# Spec Delta

## MODIFIED Requirements

### Requirement: 屏幕共享暂停与恢复

语音频道、群通话与私信通话的屏幕共享 SHALL 支持暂停与恢复；暂停 MUST 停止发布并保留上次目标，恢复 MUST 无需重新选择；状态变化 MUST 同步到服务端与其他参与者。

#### Scenario: 暂停共享

- **WHEN** 用户在语音房间共享中点击暂停
- **THEN** 停止发布并移除本地屏幕画面，按钮变为恢复，服务端 `screen=false`

#### Scenario: 恢复共享

- **WHEN** 用户在暂停状态点击恢复
- **THEN** 使用上次目标重新发布，按钮恢复为暂停态

#### Scenario: 停止共享

- **WHEN** 用户在共享或暂停中点击共享按钮
- **THEN** 结束共享并清除保存的目标

#### Scenario: 入口一致

- **WHEN** 用户在语音房间、群通话浮窗或私信通话浮窗操作共享
- **THEN** 三个入口的暂停、恢复、停止语义一致

#### Scenario: 私信通话暂停

- **WHEN** 用户在私信通话共享中点击暂停
- **THEN** 停止发布并同步 `screen=false`，对方不再显示共享中；点击恢复后重新发布
