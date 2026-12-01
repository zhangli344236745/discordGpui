# 语音消息能力差距

> 评估日期：2026-12-01
> 结论：语音消息已覆盖录制预览、波形、播放/暂停/拖动/变速、跨平台、上传进度、降噪与转发下载，**与 Discord 约 60% 对齐**。
> 主要剩余差异：自动转录、目标平台实机验收、采样级无缝 seek。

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
| V10 | 转发/下载 | 可转发、下载 | 语音转发保留卡片，卡片/菜单可下载音频 | ✅ 已对齐 |
| V11 | 播放速度 | 0.5×–2× 变速 | 0.5×/1×/1.5×/2× 循环 | ✅ 已对齐 |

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
| V10 | `voice-message-forward-download` | 转发保留语音卡片、卡片/菜单下载音频 | ✅ 已完成 |
| V11 | `voice-message-playback-rate` | 0.5×–2× 变速播放，进度同步 | ✅ 已完成 |

## 平台录制配置

- macOS：`avfoundation|:0`
- Windows：`dshow|audio=Microphone`
- Linux：`pulse|default`
- 覆盖：`DGPUI_VOICE_INPUT="alsa|default"`
- 播放：macOS `afplay`，其他平台 `ffplay`（随 ffmpeg 安装）。

## 下一步

V1–V5、V3b、V3c、V7、V9、V10、V11 已完成。剩余：V6 自动转录（需外部 STT 凭证）、Windows/Linux 实机验收、采样级无缝 seek。

可继续优化但不阻塞商用：下载分片进度、语音消息文字备注、播放速度持久化。

## 本轮完成

- 语音卡片新增速度按钮：0.5× → 1× → 1.5× → 2× 循环。
- 播放中变速从当前音频位置继续；暂停中变速只更新恢复速度。
- 进度、波形着色与结束判断按速度折算；拖动定位沿用当前速度。
- ffplay 使用 `atempo` 滤镜，macOS/Linux/Windows 行为一致。
