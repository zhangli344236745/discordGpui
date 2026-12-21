# Proposal

## Why

音板收藏只能逐个点击星标取消，收藏较多时无法一次清空；开启「仅看收藏」后清空收藏还会停留在无结果的筛选状态。

## What Changes

- 音板面板「收藏」快捷区新增「清空收藏」操作；清空收藏列表时自动关闭「仅看收藏」筛选。
- 收藏列表持久化为空，后续可重新收藏；补充英文文案、OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：音板一键清空收藏并复位仅看收藏筛选。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/voice_room.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
