# Spec Delta

## ADDED Requirements

### Requirement: 移动语音成员

系统 SHALL 支持管理员把语音成员移动到同服务器的另一个语音或 Stage 频道，并让被移动客户端自动切换。

#### Scenario: 权限校验

- **WHEN** 成员拥有 `MOVE_MEMBERS` 或 `MANAGE_CHANNELS` 并提交 `action=move`
- **THEN** 移动请求被接受并写入审计日志

#### Scenario: 移出与移动权限

- **WHEN** 无 `MOVE_MEMBERS` 且无 `MANAGE_CHANNELS` 的成员执行 `move` 或 `remove`
- **THEN** 返回 403

#### Scenario: 目标校验

- **WHEN** 提供不存在的、异服务器的、非语音/Stage 的或与当前相同的频道
- **THEN** 返回 400 或 404，且不修改参与者

#### Scenario: 房间投影与广播

- **WHEN** 移动成功
- **THEN** 旧房间不再包含该成员，并广播 `VOICE_STATE_UPDATE`，`moderated` 包含 `action=move` 与 `target_channel_id`

#### Scenario: 客户端自动切换

- **WHEN** 被移动成员收到包含自己的 `move` 广播
- **THEN** 客户端自动切换到目标频道并重新加入语音房间

#### Scenario: 离线本地音板

- **WHEN** 离线演示参与者没有服务端 user_id
- **THEN** 不显示移动操作
