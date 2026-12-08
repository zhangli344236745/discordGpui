# Design

## 采集

- 复用 `MicCaptureSession`：macOS 用 AVAudioEngine 写 WAV，其他构建回退 ffmpeg。
- 语音消息与麦克风测试共享同一原生采集实现，避免两套权限逻辑。
- 录制上限仍由界面计时器控制（600 秒）。

## 转换

- `record::wav_to_ogg` 调用 ffmpeg 读取 WAV 并输出 Ogg Opus 64kbps VBR。
- ffmpeg 只访问文件，因此不需要麦克风 TCC。
- 转换在后台线程执行，UI 显示「正在转换音频…」。
- 成功后删除 WAV，保留 Ogg；失败删除临时结果并提示。

## 生命周期

- 停止：`MicCaptureSession::stop` 校验时长与文件大小，返回路径。
- 取消：停止会话并删除临时文件。
- 预览：`finish_voice_recording` 计算波形、设置草稿与提示。
- 上传与转写仍按原 Ogg 路径处理，无协议变化。

## 验证

- client-e2e：2 秒录音后断言 `voice message ready ... ext=ogg size>0`。
- 打包 App 实测：2.025 秒，Ogg 15,609 字节。
