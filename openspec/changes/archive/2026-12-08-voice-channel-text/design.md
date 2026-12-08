# Design

## 服务端

- `send_message` 接受 `text`、`voice`、`stage` 三类频道；论坛频道仍只使用帖子。
- 权限、邮箱验证、慢速模式、自动审核、Bot 安装校验保持一致。
- 读取、导出、回应、编辑等接口本就不区分频道类型，无需改动。
- 定时消息与投票仍限制在文本频道，避免语义混乱。

## 客户端

- 点击语音/Stage 频道时先 `select_channel`，再 `toggle_voice`：
  - 频道已加入时 `toggle_voice` 会离开，但聊天保持打开。
- 聊天头部图标：语音 `Volume2`、Stage `Radio`、论坛 `MessageSquare`、文本 `Hash`。
- 语音记录与私信通话记录分开：只记录服务器语音频道。

## 语音记录

- `voice_joined_at` 在加入/切换频道时记录起点；离开或切换到新频道时结算时长。
- `VoiceSessionRecord { server, channel, joined_at, duration_secs }`，最多 30 条，仅内存。
- 面板按当前服务器与频道过滤；进行中的会话显示「已加入 X」。
- 清空只影响当前频道。

## 取舍

- 记录不持久化、不跨设备。
- 不把加入/离开写成聊天系统消息，避免污染消息列表。
- 语音频道暂不支持投票与定时消息。
