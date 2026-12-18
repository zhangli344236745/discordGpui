# Design

- 状态：`confirm_clear_call_history: bool`、`confirm_clear_voice_history: bool`，默认 false。
- 面板清空按钮首次点击调用 `request_clear_call_history` / `request_clear_voice_history` 仅切换确认态；确认按钮调用原 `clear_*_history`（执行后复位）；取消调用 `cancel_clear_*_history`。
- 打开/关闭对应面板、重置会话时复位确认态。
- UI：确认态展示 `call-history-clear-confirm` / `call-history-clear-cancel`（语音记录同理，前缀 `voice-history-`）。
