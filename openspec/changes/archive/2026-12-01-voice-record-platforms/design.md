# Design

## Context

录制命令硬编码 `avfoundation` 且 cfg 限制 macOS；播放使用 `/usr/bin/afplay` 且非 macOS 为空操作。

## Goals / Non-Goals

**Goals：** 三平台可录制与播放；设备可覆盖；失败提示明确。

**Non-Goals：** 设备枚举 UI、自动检测 PulseAudio/ALSA、Windows 专用音频库、降噪。

## Decisions

- `input_args_for(platform, override)` 返回 `-f fmt -i device`；默认 mac avfoundation/:0、Windows dshow/audio=Microphone、Linux pulse/default。
- `DGPUI_VOICE_INPUT` 使用 `格式|设备`，便于 ALSA/其他设备。
- 播放 `audio_command`：mac afplay，其他 ffplay `-nodisp -autoexit`。
- 录制仍用 ffmpeg AAC/m4a，最长 5 分钟。
- 测试解析与默认值；实际平台构建需目标机验证。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| Windows 默认设备名不匹配 | 环境变量覆盖 |
| Linux 无 PulseAudio | 覆盖为 `alsa|default` |
| ffplay 缺失 | 提示安装 ffmpeg/手动播放 |
| 未实机验证 | 文档标注需目标平台验收 |
