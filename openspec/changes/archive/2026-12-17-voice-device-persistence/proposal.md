# Proposal

## Why

声音与视频设置中的输入/输出设备切换只在本次语音引擎会话内有效，重启客户端后会回到系统默认设备；Discord 会记住用户选择的麦克风与扬声器。

## What Changes

- 用户偏好新增已选输入/输出音频设备 ID 与名称（`Preferences` 附加可选字段），重启后恢复选择。
- 语音引擎启动时自动下发已保存的录音/播放设备；设备列表到达后若保存的设备不存在则回退到第一个可用设备并下发。
- 声音与视频设置页继续显示已保存的设备名，加入语音后可直接循环切换并持久化。
- 更新 OpenSpec、roadmap 与测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：音频输入/输出设备选择跨重启持久化并自动应用。

## Impact

- **服务端**：无接口变更。
- **客户端**：`data/persist.rs`、`app.rs`、`i18n.rs`（文案如有）。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
