# Design

## 服务端

- 权限 `MOVE_MEMBERS` 加入 `PERMISSIONS`，不加入 `BASE_PERMISSIONS`。
- `moderate_participant` 权限映射：`move` 与 `remove` 需要 `MOVE_MEMBERS` 或 `MANAGE_CHANNELS`。
- `move` 参数 `channel_id`：
  - 必须是同服务器且 `kind in (voice, stage)` 的频道，且不等于当前房间频道；
  - 对旧房间执行 RoomService `remove_participant`（可用时），删除旧 `voice_participants` 行；
  - 广播 `VOICE_STATE_UPDATE`：`participants` 为旧房间剩余成员，`moderated` 包含 `user_id`、`action="move"`、`target_channel_id`。
- 不预建目标房间投影，由被移动客户端加入目标频道后创建并同步；离线或拒绝时保持离开状态。

## 客户端

- `MOVE_MEMBERS` 加入权限清单、角色模板与种子；`PERMISSIONS` 共 16 项。
- `VoicePermissionsDto` 增加 `move_members`，驱动参与者行移动按钮。
- `voice_move_target` 保存待移动的成员 ID；语音房间展示频道选择列表（同服务器、语音/Stage、排除当前频道），选择后调用新 API 并在成功后清除选择、等待广播。
- `moderated.action=move` 且目标为本人时，按 `target_channel_id` 反查服务器与频道名并调用 `toggle_voice` 切换；无法定位时提示。
