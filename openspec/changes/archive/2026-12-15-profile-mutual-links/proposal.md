# Proposal

## Why

资料卡「共同关系」只能阅读名称，无法直接跳转；看到共同服务器或共同好友后还要自己去找。

## What Changes

- 共同服务器改为可点击芯片：切换到该服务器并关闭资料卡。
- 共同好友改为可点击芯片：打开对方资料卡。
- 共同私信数量保持只读。
- 找不到本地名称对应项时点击无副作用。

## Capabilities

（无新增）

### Modified Capabilities

- `client-social`：资料卡共同关系可跳转。

## Impact

- **客户端**：`app.rs`、`ui/profile_card.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
