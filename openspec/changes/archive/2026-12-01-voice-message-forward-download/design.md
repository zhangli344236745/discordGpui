# Design

## 转发

服务端 `forward_message` 在复制附件之外，读取来源消息的 `msg_type` 与 `payload`：

- 来源 `msg_type == "voice"` 时，目标消息 `msg_type` 也写 `"voice"`。
- 复制 `duration_ms`、`waveform` 两个 payload 字段，并保留 `forward_from`。
- 其他类型维持原有 `"forward"` 行为。

客户端水合逻辑已支持任意 `msg_type` 下读取 `forward_from`，因此转发后的语音卡片会同时显示来源提示、时长与波形。

## 下载

- 卡片右侧提供独立下载按钮，放在可点击播放区域之外，避免点击冒泡触发播放。
- 消息菜单增加「下载语音」，与卡片按钮复用同一处理方法。
- 后台线程用 `ureq` 拉取音频，成功后弹系统保存对话框；默认文件名由 `voice::download_filename` 生成：
  - 前缀 `voice-<消息ID前8位>`，消息 ID 为空时使用时间戳；
  - 扩展名取 URL 路径中的 `ogg/opus/m4a/mp3/wav/webm`，缺省 `ogg`。
- 提示条独立于转发提示，避免文案串台；切换会话时清除。

## 取舍

- 下载复用完整字节读取，暂不做分片进度；语音最长 10 分钟（Opus 64kbps 约 4.8MB），可接受。
- 不改变存储与鉴权：音频 URL 仍为服务端返回的公开/预签名地址。
