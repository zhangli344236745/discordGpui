# Design

## 状态

- `push_to_talk`：偏好开关；
- `ptt_active`：本次按住状态。

## 按键

- key down `v` 且无修饰键、根焦点、已在语音频道、未按住 → `SetMic(true)`；
- key up `v` 且按住 → `SetMic(false)`；
- 输入框聚焦时根焦点不在根元素，不触发；
- 开启 PTT 时立即关闭常开麦克风。

## 持久化

复用本地偏好 JSON 的 `push_to_talk` 字段，自动保存。

## 取舍

- v1 固定 V 键，暂不支持自定义；
- PTT 只影响语音频道，不影响私信/群组通话；
- 不做按住延迟或噪声门。
