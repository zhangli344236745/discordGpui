# Proposal

## Why

服务器频道多时，常用频道需要在分类里反复寻找；Discord 的收藏频道可以把常用入口固定到侧栏顶部。

## What Changes

- 新增 `channel_favorites` 表（用户 + 服务器频道）。
- 新增收藏列表 / 收藏 / 取消收藏接口；只允许自己已加入服务器的频道。
- 频道菜单新增「收藏频道 / 取消收藏频道」。
- 侧栏顶部新增「收藏」区，显示当前服务器收藏频道与未读。
- 收藏跨设备同步，新增 `CHANNEL_FAVORITES_UPDATE` 用户级事件；离线保留本地。

## Capabilities

（无新增）

### Modified Capabilities

- `client-server-content`：频道收藏与侧栏收藏区。
- `realtime-gateway`：收藏变更事件。

## Impact

- **服务端**：`models/user.py`、`models/__init__.py`、`api/v1/users.py`、`realtime/events.py`、迁移、pytest。
- **客户端**：`net/api.rs`、`data/persist.rs`、`app.rs`、`ui/channel_menu.rs`、`ui/channel_sidebar.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
