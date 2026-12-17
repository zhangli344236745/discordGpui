# Proposal

## Why

语音房间邀请面板最多只展示 8 位好友，好友较多时难以快速找到目标；离线状态下也无搜索入口。

## What Changes

- 邀请面板新增好友搜索输入框（占位「搜索好友」），按好友名称不区分大小写过滤，在线优先排序后再截取前 8 位。
- 搜索无结果时显示「没有匹配的好友」，无好友时仍显示「暂无好友可邀请」。
- 打开/关闭邀请面板时清空搜索词；输入变化即时刷新面板。
- 更新 OpenSpec 与 roadmap，并补充匹配纯函数测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音邀请面板好友搜索过滤。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/voice_room.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
