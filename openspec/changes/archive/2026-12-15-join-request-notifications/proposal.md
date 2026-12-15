# Proposal

## Why

加入申请通知目前被当成未读频道通知，点击无法跳到审批页；审批结果通知也无法定位服务器。

## What Changes

- 通知类型新增「加入申请」；系统筛选包含该类型。
- 通知目标新增「服务器」与「服务器加入申请页」。
- 点击申请通知：切换到对应服务器并打开服务器设置「加入申请」。
- 点击审批结果/其它服务器通知：切换到对应服务器。
- 服务端：申请通知 `target_kind=join_request`，拒绝时新增结果通知。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：加入申请通知展示与跳转。

## Impact

- **服务端**：`api/v1/servers.py`、pytest。
- **客户端**：`data/models.rs`、`net/hydrate.rs`、`app.rs`、`ui/chat/inbox_panel.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
