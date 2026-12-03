# Design

- `voice_cache_path(url)` 用 URL 的 `DefaultHasher` 生成 `dgpui-voice-<hash>.audio`。
- `cached_voice_path(url)` 仅在文件存在时返回。
- 首次播放缺失时下载并写缓存；后续 seek 直接复用。
- 播放结束不删除缓存，交由系统临时目录清理。

## 取舍

- 不做容量上限/主动清理；单条语音最长 10 分钟，缓存量可控。
- URL 带短期签名变化时会产生新缓存，符合内容可能变化的预期。
