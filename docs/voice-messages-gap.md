# 语音消息能力差距

> 评估日期：2026-12-01
> 结论：当前语音消息是「能录、能发、能播」的最小闭环，**与 Discord 约 35% 对齐**。
> 主要差异在录制体验、波形/播放控制、跨平台与可访问性。

## 差距清单

| 编号 | 能力 | Discord | 当前实现 | 差距 |
| --- | --- | --- | --- | --- |
| V1 | 录制预览 | 停止后先预览，可试听/删除/发送 | 停止即上传发送 | 无预览、无法取消 |
| V2 | 录制计时/取消 | 显示时长，可取消 | 只显示「录音中」 | 无计时、无取消按钮 |
| V3 | 波形 | 实时波形 + 消息波形 | 无波形 | 无音频可视化 |
| V4 | 播放控制 | 播放/暂停、进度、拖动 | 点击整卡播放，不能暂停/定位 | 无进度与停止 |
| V5 | 时长上限 | 约 10 分钟 | 10 分钟 | ✅ 已对齐 |
| V6 | 跨平台录制 | macOS/Windows/Linux | 仅 macOS ffmpeg | 平台缺失 |
| V7 | 上传进度/取消 | 显示进度、可取消 | 无进度、不可取消 | 大文件体验差 |
| V8 | 自动转录 | 可选文字转录 | 无 | 可访问性缺口 |
| V9 | 降噪/增益 | 录制降噪 | afftdn + dynaudnorm | ✅ 基础对齐 |
| V10 | 转发/下载 | 可转发、下载 | 可转发附件、下载附件 | 语音卡片未直达下载 |

## 推进计划

| 顺序 | OpenSpec change | 内容 | 状态 |
| --- | --- | --- | --- |
| V1 | `voice-message-preview` | 录制计时、取消、停止后预览/试听/删除/发送；上限 5 分钟 | ✅ 已完成 |
| V2 | `voice-message-waveform` | 录制后生成波形，消息卡片显示波形 | ✅ 已完成（并入 V1） |
| V3 | `voice-message-playback` | 播放/停止、进度条、完成后复位 | ✅ 已完成 |
| V3b | `voice-message-pause-resume` | 暂停保存位置、从位置续播 | ✅ 已完成 |
| V3c | `voice-message-seek` | 拖动波形定位，播放中即时跳转 | ✅ 已完成 |
| V7 | `voice-live-waveform` | 录制中实时绘制 | ✅ 已完成 |
| V4 | `voice-record-platforms` | Windows/Linux 录制命令与配置 | ✅ 已完成（需目标平台验收） |
| V5 | `voice-message-upload-progress` | 上传进度与取消 | ✅ 已完成 |
| V6 | `voice-transcription` | 可选外部转录服务 | 暂停：需外部 Speech-to-Text 凭证 |

## 平台录制配置

- macOS：`avfoundation|:0`
- Windows：`dshow|audio=Microphone`
- Linux：`pulse|default`
- 覆盖：`DGPUI_VOICE_INPUT="alsa|default"`
- 播放：macOS `afplay`，其他平台 `ffplay`（随 ffmpeg 安装）。

## 下一步

V1–V5、V3b、V3c、V7、V9 已完成。剩余：V6 自动转录（需外部 STT 凭证）、Windows/Linux 实机验收、采样级无缝 seek。

## 本轮目标

- 录制显示秒数，可取消。
- 停止后进入预览：本地试听、删除、发送。
- 最长 5 分钟。
- 生成并保存波形数据，为 V2/V3 打基础。
