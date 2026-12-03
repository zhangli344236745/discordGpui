# Design

## 配置

服务器环境变量：

- `STT_BASE_URL`：OpenAI 兼容 API 根地址，如 `https://api.openai.com/v1`
- `STT_API_KEY`
- `STT_MODEL`（默认 `whisper-1`）
- `STT_LANGUAGE`（默认 `zh`）

未配置 `STT_BASE_URL` 或 `STT_API_KEY` 时接口返回 501。

## 后端流程

`POST /api/v1/messages/{id}/transcribe`

1. 依次查找频道消息、私信消息、群组消息，并校验当前用户可访问。
2. 读取消息首个附件音频；已存在 `payload.transcript` 时直接返回。
3. 调用 OpenAI 兼容 `/audio/transcriptions` 上传音频。
4. 将文本写入 payload，提交并广播对应 `MESSAGE_UPDATE`。
5. 返回 `{message_id, transcript}`。

同一消息重复请求命中缓存，不重复调用外部服务。

## 客户端

- `VoiceMessage` 新增 `transcript`。
- 卡片显示转录文本（最多 2 行 + 自然换行）。
- 「转写」按钮调用接口；进行中显示「转写中…」。
- 成功后本地更新消息并等待实时事件同步；失败用全局提示。

## 取舍

- 不做自动后台转写，避免未配置时产生大量失败请求；由用户主动触发。
- 不做翻译，仅原文转录。
- 外部服务不可用时保留原语音播放能力。
