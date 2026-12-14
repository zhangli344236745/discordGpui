# Proposal

## Why

发现页收藏只存在本机快照，无法跨设备同步；换设备后收藏丢失。

## What Changes

- 新增 `discover_favorites` 表（用户 × 服务器）。
- 新增 `GET/PUT/DELETE /users/@me/discover-favorites`。
- 进入发现页时拉取服务端收藏并覆盖本地。
- 在线切换收藏乐观更新，失败回滚并提示。
- 保留本地快照作为离线回退。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：发现页收藏跨设备同步。
- `client-platform`：收藏同步与离线回退。

## Impact

- **服务端**：`models/user.py`、`api/v1/users.py`、迁移、pytest。
- **客户端**：`net/api.rs`、`app.rs`、`ui/discover.rs`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
