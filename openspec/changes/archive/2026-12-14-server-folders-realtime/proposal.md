# Proposal

## Why

服务器文件夹只在启动时拉取；同一账号在另一台设备创建、移动、折叠或删除文件夹后，本机要重启才能看到，跨设备体验不完整。

## What Changes

- 新增 Gateway 事件 `SERVER_FOLDERS_UPDATE`（user scope，空载荷）。
- 文件夹新建、修改、排序、删除后向该用户所有在线设备推送。
- 客户端收到事件后重新拉取文件夹列表并刷新服务器栏。
- 事件不入 Bot 下行事件表，不影响 Bot 权限。

## Capabilities

（无新增）

### Modified Capabilities

- `realtime-gateway`：文件夹变更事件。
- `client-platform`：文件夹多端实时同步。

## Impact

- **服务端**：`realtime/events.py`、`api/v1/users.py`、pytest。
- **客户端**：`app.rs`。
- **文档**：`docs/backend-api.md` 下行事件表。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
