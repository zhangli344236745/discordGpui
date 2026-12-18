# Design

- 组合纯函数：
  - `ptt_binding_from_parts(key, ctrl, alt, shift, cmd) -> String`：主键归一化为单字符 ASCII 字母/数字（非法回退 v），按 `ctrl+alt+shift+cmd` 顺序拼接 `+`。
  - `parse_ptt_binding(binding) -> (String, bool, bool, bool, bool)`：拆分修饰键与主键，规范化后返回；缺主键时回退 `v`。
  - `normalize_ptt_binding` = 上述格式化；`ptt_binding_label` 生成 `Ctrl + Alt + Shift + Cmd + X` 风格；`ptt_binding_matches(binding, key, ctrl, alt, shift, cmd)` 精确匹配；`ptt_binding_key(binding)` 返回主键。
- 偏好 `push_to_talk_key` 继续复用，加载时 `normalize_ptt_binding`；`ptt_key_label` 返回绑定标签。
- 录制监听用 `KeyDownEvent.keystroke.modifiers` 的 control/alt/shift/platform 与 `key` 生成绑定；Esc 取消。
- 按下事件使用 `ptt_binding_matches`；松开事件用 `ptt_binding_key` 比较主键。
