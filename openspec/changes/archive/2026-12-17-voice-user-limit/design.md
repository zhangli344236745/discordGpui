# Design

## 服务端

- `Channel.user_limit` Integer 默认 0，范围 0–99；0 表示不限。
- `ChannelCreate` 接受 `user_limit`，`ChannelPatch` 接受 `user_limit`，`ChannelOut` 返回。
- `PATCH /channels/{id}`：非 voice/stage 频道设置 `user_limit` 返回 400；语音频道写入并写入频道审计日志，广播 `CHANNEL_UPDATE`。
- `join_voice`：若 `channel.user_limit > 0` 且当前 `voice_participants` 中没有该用户，统计房间参与者；达到上限时返回 409 `CONFLICT`（字段 `channel_id`）。已有参与者行（重连/刷新 token）不占新名额。

## 客户端

- `Channel`/`ChannelDto` 增加 `user_limit`；hydrate 与本地构造默认 0。
- 频道菜单语音/Stage 项新增「设置人数上限」；弹层输入 0–99，0 表示不限，非法输入本地提示不关闭。
- 保存时乐观更新本地频道 `user_limit` 并 `PATCH` 服务端；失败回滚并刷新结构。
- 频道侧栏与收藏行在 `user_limit > 0` 时显示 `N 人上限` 小标签。
