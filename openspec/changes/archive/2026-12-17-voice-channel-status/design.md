# Design

## 服务端

- `Channel.voice_status` String(100) 默认空字符串；迁移添加到 `channels`。
- `ChannelOut` 增加 `voice_status`，`ServerTreeOut`/频道接口统一返回。
- `VoiceStatusIn`：`status: str = Field(default="", max_length=100)`；`PATCH /channels/{id}/voice-status`：
  - 频道不存在/不可见由上下文返回 404；kind 不是 voice/stage 返回 404。
  - 权限：`SET_VOICE_CHANNEL_STATUS` 或 `MANAGE_CHANNELS`。
  - `status.strip()` 后写入，允许空串清空；写入频道审计日志（设置/清空）。
  - 提交后广播 `CHANNEL_UPDATE`（`{"channel": ChannelOut...}`）并返回 `ChannelOut`。
- `PERMISSIONS` 增加 `SET_VOICE_CHANNEL_STATUS`，不加入 `BASE_PERMISSIONS`。

## 客户端

- `Channel`/`ChannelDto` 增加 `voice_status`；hydrate 与本地构造默认空。
- 权限清单/角色模板/种子新增第 17 项：管理员与版主允许，只读拒绝，成员继承。
- 频道菜单语音/Stage 项新增「设置语音频道状态」；弹层输入预填当前值，Enter 或保存提交，允许空值清空；超过 100 字符本地提示不关闭。
- 保存时乐观更新本地频道 `voice_status` 并调用接口；失败回滚并提示。
- 侧栏及收藏行对非空状态显示第二行小号文本；语音房间标题副标题追加状态。
