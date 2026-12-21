# Design

- 纯函数 `unmute_voice_local_member(muted: &mut HashSet<String>, name: &str) -> bool`：存在则移除并返回 true。
- `DiscordApp::unmute_voice_local_member(name, cx)`：移除集合；若语音引擎存在发送 `VoiceCommand::SetRemoteMuted { identity: name, muted: false }`；通知重绘。
- `DiscordApp::clear_voice_local_muted(cx)`：收集当前集合逐条发送解除命令并清空集合；通知。
- 设置页 voice_video 在音量/语音输入之后新增 `group("本地静音的成员")`：空态说明；存在时列出行（`settings-voice-unmute-{index}`）与「全部取消本地静音」（`settings-voice-unmute-all`）。
