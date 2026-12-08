# Design

## 引擎

- 维护 `remote_audio: HashMap<显示名, RemoteAudioTrack>` 与 `remote_mutes: HashSet<显示名>`。
- `TrackSubscribed` 收到音频时：
  - 按 `remote_mutes` 决定 `disable()` 或 `enable()`；
  - 上报 `VoiceEvent::RemoteAudio { identity, muted }`。
- `VoiceCommand::SetRemoteMuted` 更新集合，并对已订阅轨道立即 `disable()/enable()`。
- 参与者离开时移除轨道引用；静音偏好保留。

## 客户端

- `voice_local_muted: HashSet<String>`，按显示名保存到偏好。
- 连接语音时把已保存的静音列表逐条下发，晚订阅的轨道也会被禁用。
- 语音房间每人一个耳机按钮；本地静音与服务器静音互不覆盖。

## 限制

- LiveKit 0.12 Rust ADM 不暴露逐轨道音量，因此本 change 只提供 0/100 的本地静音，不提供 25%/50% 等档位。
- 真正逐用户音量需要 SDK 增量接口或自建混音输出，留待后续。

## 测试

- e2e 增加第二个客户端加入同一语音频道：
  - 首个客户端订阅到远端音频；
  - `DISCORD_VOICE_AUTO_MUTE_REMOTE=1` 自动触发本地静音；
  - 断言引擎日志 `remote mute ... muted=true`。
