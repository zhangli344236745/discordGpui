# Proposal

## Why

语音邀请面板逐位邀请在线好友需要重复点击并重复创建邀请；用户希望一键邀请全部在线且尚未邀请的好友。

## What Changes

- 邀请面板新增「邀请全部在线 (N)」按钮：统计在线、未在当前频道且本次会话尚未邀请的好友数量。
- 点击后创建一条 1 小时、次数等于目标人数的邀请，逐个解析/创建私信并发送同一邀请文案；记录成功好友到已邀请集合与最近邀请。
- 发送中防重复点击；无可邀请对象、离线、邀请创建失败与部分失败均有提示；离开语音/切换频道清理状态（沿用现有清理）。
- 更新 OpenSpec 与 roadmap，并补充批量结果文案纯函数测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音房间一键邀请全部在线好友。

## Impact

- **服务端**：无接口变更（复用邀请创建与私信接口）。
- **客户端**：`app.rs`、`ui/voice_room.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
