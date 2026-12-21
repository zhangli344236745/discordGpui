# Proposal

## Why

逐用户本地静音会持久化保存，但设置页没有管理入口：成员不在当前语音房间时无法查看或解除本地静音，只能等待对方再次进入频道。

## What Changes

- 设置页「声音与视频」新增「本地静音的成员」分区：列出已本地静音的成员名，逐条提供「取消静音」并提供「全部取消本地静音」。
- 取消静音时同步从持久化集合移除，并在语音引擎连接时下发 `SetRemoteMuted(false)` 立即恢复该成员声音。
- 补充纯函数测试、英文文案、OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：设置页管理本地静音成员。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
