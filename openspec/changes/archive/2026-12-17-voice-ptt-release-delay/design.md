# Design

- 纯函数：
  - `PTT_RELEASE_OPTIONS = [0, 200, 500, 1000]`。
  - `normalize_ptt_release_ms(value) -> u32`：精确命中或吸附最近档位（<100→0，<350→200，<750→500，其余 1000）。
  - `next_ptt_release_ms(current)` 循环下一档；`ptt_release_label(ms)` 返回 `"{ms} ms"`。
- 状态：`push_to_talk_release_ms: u32`、`ptt_release_generation: u64`、`ptt_release_pending: bool`。
  - 按下按键：`ptt_active=true`，`ptt_release_pending=false`，`ptt_release_generation += 1`，发送 `SetMic(true)`。
  - 松开按键：`ptt_active=false`，`ptt_release_generation += 1` 取新代号；延迟 0 立即 `SetMic(false)`，否则标记 pending 并在 gpui 后台计时器到点后检查代号一致且未重新按下才发送 `SetMic(false)`。
  - 重新按下、切换按键、关闭按键说话、离开语音或重置会话均递增代号并清理 pending，必要时发送 `SetMic(false)` 取消旧的延迟闭麦。
- 设置页在按键配置行后新增 `settings-voice-ptt-release` 循环行。
