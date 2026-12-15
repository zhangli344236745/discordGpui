# Proposal

## Why

收藏频道只能按收藏时间排列；常用频道多起来后无法把最重要的入口放前面。

## What Changes

- `channel_favorites` 新增 `position`，列表按位置排序。
- 新增 `PUT /users/@me/channel-favorites/order`，支持提交部分收藏并重排。
- 频道菜单对已收藏频道提供「收藏上移 / 收藏下移」。
- 侧栏收藏区按服务端顺序展示。
- 排序失败回滚并在侧栏提示。

## Capabilities

（无新增）

### Modified Capabilities

- `client-server-content`：收藏频道排序与展示顺序。

## Impact

- **服务端**：`models/user.py`、`schemas/user.py`、`api/v1/users.py`、迁移、pytest。
- **客户端**：`net/api.rs`、`app.rs`、`ui/channel_menu.rs`、`ui/channel_sidebar.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
