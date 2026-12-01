# Design

## 状态

- `DiscordApp.voice_playback_rate: f32` 保存下一次播放的默认速度，默认 `1.0`。
- `VoicePlaybackState.rate` 保存当前播放的实际速度；播放进度按 `elapsed * rate` 折算到音频位置。
- 速度档位：`0.5 → 1.0 → 1.5 → 2.0 → 0.5`，点击卡片速度按钮循环。

## 切换行为

- 播放中切换：先按旧速度结算当前位置，再以新速度从该位置重启 ffplay，`generation` 递增使旧 ticker 退出。
- 暂停中切换：只更新 `state.rate` 与全局默认值，不启动播放。
- 非当前语音切换：只更新全局默认速度，不影响正在播放的其他语音。

## 播放

`ui::sound::play_remote_controlled(url, start_ms, rate)` 在 `rate != 1.0` 时追加 `-af atempo=<rate>`；`atempo` 支持 0.5–2.0，正好覆盖档位。`start_ms` 仍由 `-ss` 生效。

## 显示

- 卡片右侧显示速度按钮，文案如 `1×`、`1.5×`。
- 进度条与波形着色统一使用折算后的位置，避免 2× 时显示落后、0.5× 时显示超前。
- 播放结束判断同样使用折算位置。

## 取舍

- 不持久化到用户偏好；会话内默认速度即可，避免引入配置迁移。
- 不在 ffplay 外做重采样，保持实现简单；`atempo` 质量满足语音场景。
