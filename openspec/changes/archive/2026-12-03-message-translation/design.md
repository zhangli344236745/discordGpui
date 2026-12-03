# Design

## 服务

- OpenAI 兼容 `/chat/completions`，system 指令要求只输出目标语言译文。
- 目标语言由客户端传 `target`（zh/en）。
- 未配置 `TRANSLATE_BASE_URL` 或 `TRANSLATE_API_KEY` 返回 501。

## 缓存

- 消息 payload 写入 `translation: {lang, text}`。
- 同语言重复请求直接返回缓存。
- 广播对应 `MESSAGE_UPDATE`（频道/私信/群组）。

## 客户端

- `Message` 新增 `translation` 与 `translation_lang`，旧快照默认为空。
- 水合从 payload 读取译文。
- 消息菜单「翻译消息」调用接口，进行中显示禁点状态。
- 正文下方显示「译文 · 语言」块。

## 取舍

- 只保存最近一次译文；切换语言会覆盖。
- 不自动翻译，避免未配置时刷失败请求。
