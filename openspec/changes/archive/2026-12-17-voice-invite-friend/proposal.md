# Proposal

## Why

用户加入语音频道后无法在客户端内快速拉好友进来，只能手动切换服务器邀请页创建并复制链接、再打开私信粘贴，路径繁琐。

## What Changes

- 语音房间底栏新增「邀请好友」按钮，打开面板列出好友（在线优先，最多 8 位）并显示在线状态。
- 点击好友「发送邀请」：在线时在当前语音频道创建 1 小时单次邀请，解析或创建与好友的私信会话（`open_dm`），发送包含语音频道名与 `discord.gg/{code}` 的私信。
- 发送中防重复点击；成功/失败/离线/缺少私信信息均写入面板提示；离开语音时清理邀请面板状态。
- 更新 OpenSpec 与 roadmap；补充邀请文案与单元测试（状态清理/消息文案可纯函数化）。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音房间内快捷邀请好友到当前语音频道。

## Impact

- **服务端**：无接口变更（复用创建邀请、open_dm、发送私信接口）。
- **客户端**：`app.rs`、`ui/voice_room.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
