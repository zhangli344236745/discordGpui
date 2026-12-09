# Design

## 组件层翻译

- 设置页绝大多数文本通过 `shell/group/toggle_row/info_row/device_row/volume_row/small_button` 渲染。
- 在这些函数内部调用 `i18n::t()`，避免逐处修改 300+ 调用点。
- `toggle_row` 参数从 `impl Into<SharedString>` 收紧为 `&'static str`，当前调用均为字面量。
- 字典以中文原文为 key；未命中回退中文。
- 设备缺省提示与按钮文本使用同一字典。

## 覆盖范围（第二批）

- 设置页标题、分组、开关、设备/音量行、主要按钮。
- 动态状态（当前音频处理、录音中、错误提示）与少量自定义说明仍可能中文，后续第三批处理。

## 验证

- `DISCORD_LANGUAGE=en-US DISCORD_OPEN_SETTINGS=1` 启动客户端，client-e2e 验证英文设置页渲染不崩溃。
