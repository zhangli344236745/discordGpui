# Proposal

## Why

频道与私信侧栏有未读角标，但服务器栏完全没有未读提示；收起的文件夹也看不出内部是否有新消息。

## What Changes

- 服务器图标右下角显示该服务器所有可见频道的未读总数。
- 静音服务器使用灰色角标，未静音使用红色角标。
- 收起文件夹时，文件夹图标显示成员未读聚合角标；全部成员静音时用灰色。
- 展开文件夹时不重复显示聚合角标，由各服务器角标表达。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：服务器栏未读角标。

## Impact

- **客户端**：`app.rs`（未读聚合）、`ui/server_rail.rs`。
- **服务端**：无变更（复用 `channels[].unread`）。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
