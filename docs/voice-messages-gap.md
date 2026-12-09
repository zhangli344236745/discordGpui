# 语音消息能力差距

> 评估日期：2026-12-03
> 结论：录制预览、计时/取消、实时与消息波形、播放/暂停/续播/拖动/变速、上传进度、三项音频处理、连接诊断、摄像头设备/画质、转发与下载均已具备，**与 Discord 约 97% 对齐**。
> 主要剩余差异：逐用户音量档位、STT 凭证实测、Windows/Linux 实机验收、采样级无缝 seek。

## 差距清单

| 编号 | 能力 | Discord | 当前实现 | 差距 |
| --- | --- | --- | --- | --- |
| V1 | 录制预览 | 停止后预览，可试听/删除/发送 | 预览、试听、删除、发送 | ✅ 已对齐 |
| V2 | 录制计时/取消 | 显示时长，可取消 | 计时、5→10 分钟、取消 | ✅ 已对齐 |
| V3 | 波形 | 实时波形 + 消息波形 | 实时电平 + 32 段消息波形 | ✅ 已对齐 |
| V4 | 播放控制 | 播放/暂停、进度、拖动 | 播放/暂停/续播/拖动/变速 | ✅ 已对齐 |
| V5 | 时长上限 | 约 10 分钟 | 10 分钟 | ✅ 已对齐 |
| V6 | 跨平台录制 | macOS/Windows/Linux | 三平台命令与覆盖 | ✅ 代码完成，需实机验收 |
| V7 | 上传进度/取消 | 显示进度、可取消 | 真实字节进度与取消 | ✅ 已对齐 |
| V8 | 自动转录 | 可选文字转录 | 可配置 STT、缓存与卡片展示 | ✅ 代码完成，需凭证实测 |
| V9 | 降噪/增益 | 录制降噪 | afftdn + dynaudnorm | ✅ 基础对齐 |
| V10 | 转发/下载 | 可转发、下载 | 转发保留卡片，可下载 | ✅ 已对齐 |
| V11 | 播放速度 | 0.5×–2× | 0.5×/1×/1.5×/2× | ✅ 已对齐 |
| V12 | 速度持久化 | 记住偏好 | 会话内有效 | ⏳ 待完成 |
| V13 | 下载进度 | 显示进度、可取消 | 分块进度与取消 | ✅ 已对齐 |
| V14 | 键盘无障碍 | 聚焦播放/定位 | 选中卡片后空格/方向键/Home/End | ✅ 已对齐 |
| V15 | 采样级 seek | 精确跳转 | 重启 ffplay + `-ss` 近似定位；已加播放缓存 | ⏳ 可接受近似 |
| V16 | 音频处理 | 回声消除/降噪/自动增益 | 三项开关、持久化、硬件优先与生效状态 | ✅ 已对齐 |
| V17 | 连接诊断 | 延迟/丢包/抖动/码率 | 5 秒采样并在语音面板展示 | ✅ 已对齐 |
| V18 | 摄像头设备/画质 | 多摄像头、480p–1080p | 设备枚举、画质档位、实际分辨率回退、镜像预览 | ✅ 已对齐 |
| V19 | 视频布局 | 网格/聚焦/全屏/画中画 | 自适应 1–4 列、聚焦全屏、F/Esc、本端画中画 | ✅ 已对齐 |
| V20 | 屏幕共享增强 | 帧率、系统音频 | 10/15/30fps、ScreenshareAudio 48kHz 立体声、失败回退 | ✅ 已对齐 |
| V21 | 共享区域 | 拖拽选择区域 | 实时预览拖拽、偶数裁剪、恢复整屏 | ✅ 已对齐 |
| V22 | 语音频道文字 | 聊天与通话记录 | 语音/Stage 频道收发文字、本地会话记录 | ✅ 已对齐 |
| V23 | 逐用户本地静音 | 本地静音单人 | 耳机按钮、持久化、晚订阅立即禁用 | ✅ 已对齐（音量档位待 SDK） |
| V24 | 加入前预览 | 不加入语音先看画面 | 独立采集、设备/画质切换、镜像与权限提示 | ✅ 已对齐 |
| V25 | 麦克风测试 | 进房前检查输入 | 原生进程内采集、10 秒录音、实时电平、峰值与回放 | ✅ 已对齐 |
| V26 | 记录持久化 | 重启后保留 | 语音会话记录随账号快照保存与恢复 | ✅ 已对齐 |
| V27 | 语音消息原生录制 | 打包 App 可靠录音 | 原生 WAV 采集、文件转换 Ogg、实时电平与波形 | ✅ 已对齐 |

## 推进计划

| 顺序 | OpenSpec change | 内容 | 状态 |
| --- | --- | --- | --- |
| V1–V11 | 见 `openspec/changes/archive` | 预览/波形/播放/定位/平台/上传/降噪/转发/变速 | ✅ 已完成 |
| V12 | `voice-rate-persistence` | 播放速度写入用户偏好并恢复 | ⏳ 进行中 |
| V13 | `voice-download-progress` | 下载分片进度与取消 | ✅ 已完成 |
| V14 | `voice-keyboard-controls` | 卡片聚焦、空格播放、方向键定位 | ✅ 已完成 |
| V8 | `voice-transcription` | 外部 STT 转录 | ✅ 代码完成（需凭证实测） |
| V16–V17 | `voice-audio-diagnostics` | 回声消除/自动增益 + 连接诊断 | ✅ 已完成 |
| V18 | `voice-video-devices` | 摄像头枚举、分辨率档位、镜像预览 | ✅ 已完成 |
| V19 | `voice-video-layout` | 全屏/画中画/聚焦切换 | ✅ 已完成 |
| V20 | `voice-screen-share-plus` | 共享系统音频、帧率档位 | ✅ 已完成 |
| V21 | `voice-screen-region` | 拖拽选择共享区域 | ✅ 已完成 |
| V22 | `voice-channel-text` | 语音频道内文字聊天、通话记录 | ✅ 已完成 |
| V23 | `voice-local-mute` | 逐用户本地静音 | ✅ 已完成 |
| V24 | `voice-camera-preview` | 加入前摄像头预览 | ✅ 已完成 |
| V25 | `voice-mic-test` | 麦克风测试与回放 | ✅ 已对齐 |
| V25b | `voice-native-mic-test` | 原生麦克风采集 | ✅ 已完成 |
| V26 | `voice-history-persistence` | 语音记录持久化 | ✅ 已完成 |
| V27 | `voice-native-recording` | 语音消息原生录制 | ✅ 已完成 |
| V28 | `group-call-history` | 群组通话记录与跳转 | ✅ 已完成 |
| V29 | `call-summary-cards` | 通话摘要卡片与回拨 | ✅ 已完成 |
| V30 | `call-summary-timeout` | 响铃超时摘要 | ✅ 已完成 |
| V31 | `call-missed-notify` | 未接来电通知与参与者资料 | ✅ 已完成 |
| V32 | `call-participant-duration` | 参与者个人停留时长 | ✅ 已完成 |
| V33 | `group-call-invite-timeout` | 群组邀请超时与未接通知 | ✅ 已完成 |
| V34 | `voice-analytics` | 服务器语音使用统计 | ✅ 已完成 |
| V35 | `voice-analytics-csv-export` | 语音统计 CSV 导出 | ✅ 已完成 |
| V36 | `voice-per-user-volume` | 逐用户音量档位 | ⏳ 需 SDK 或自建混音 |
| V37 | `voice-cross-platform-capture` | Windows/Linux 摄像头与屏幕共享 | ⏳ 规划中 |
| V38 | `voice-analytics-peak-users` | 语音峰值并发与 Top 用户 | ✅ 已完成 |
| V39 | `voice-analytics-drilldown` | 语音统计按频道/成员钻取 | ✅ 已完成 |
| V40 | `voice-analytics-recent-sessions` | 语音统计最近会话明细 | ✅ 已完成 |
| V41 | `voice-session-detail-pagination` | 语音会话明细分页加载 | ✅ 已完成 |
| V42 | `voice-session-details-csv` | 语音会话明细 CSV 导出 | ✅ 已完成 |
| V6 | Windows/Linux 实机验收 | 目标平台验证 | 待平台 |
| V15 | 采样级 seek | 精确音频定位 | 可选优化 |

## 播放缓存

- 首次播放按 URL 下载到系统临时目录；拖动定位/续播复用缓存。
- 缓存文件不主动删除，由系统临时目录清理。

## 转录配置

- `STT_BASE_URL`：OpenAI 兼容 API 根地址（如 `https://api.openai.com/v1`）
- `STT_API_KEY`
- `STT_MODEL`：默认 `whisper-1`
- `STT_LANGUAGE`：默认 `zh`

未配置时转写接口返回 501，语音播放不受影响。

## 平台录制配置

- macOS：`avfoundation|:0`
- Windows：`dshow|audio=Microphone`
- Linux：`pulse|default`
- 覆盖：`DGPUI_VOICE_INPUT="alsa|default"`
- 播放：macOS `afplay`（提示音），语音消息统一 ffplay（随 ffmpeg 安装）。

## 下一步

剩余按 V8 / V6 / V15 处理；V8 需要 `STT_BASE_URL` / `STT_API_KEY` 等外部凭证后再启动。
