# Design

- 纯函数改为可返回任意键：
  - `normalize_ptt_key(value) -> String`：trim + 小写；仅接受单个 ASCII 字母或数字，否则返回 `"v"`。
  - `next_ptt_key(current) -> String`：在 V/B/N/T 预设中循环；当前为自定义键时回到 `"v"`。
  - `ptt_key_label(key) -> String`：归一化后转大写（单字符）。
- 状态 `ptt_key_capture: bool`。
  - `toggle_ptt_key_capture(cx)` 切换监听并 `cancel_ptt_release(true)`；进入监听/取消/设置关闭均清理。
  - `handle_shortcut` 开头处理监听：Esc 取消；单字符 ASCII 字母/数字写入 `push_to_talk_key` 并退出监听；其他键吞掉不触发快捷键。
- 设置页按键行显示监听提示，说明文案更新为任意字母/数字 + 录制方式 + 松手延迟说明。
