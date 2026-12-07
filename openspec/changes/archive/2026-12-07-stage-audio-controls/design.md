# Design

## 服务端

- 房间名 `server_room(server_id, channel_id)`；
- `join` → `mute_published_track(..., True)`；
- `promote` → speaker 为 False，其余为 True；
- RoomService 失败只记录日志，不阻断席位变更。

## 客户端

- `stage_my_role` 记录上次角色；
- 变为 speaker 时自动 `SetMic(true)`，变为听众/申请者时关闭；
- 发言者显示麦克风按钮，可直接切换；
- 结束 Stage 时若当前在对应语音房间则退出。

## 取舍

- 不做举手排队顺序；
- 不强制端到端静音，仅依赖 LiveKit track mute；
- 不支持 Stage 视频。
