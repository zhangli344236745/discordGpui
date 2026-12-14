# Proposal

## Why

服务器文件夹创建后顺序固定，成员在服务器栏里按全局服务器顺序展示，用户保存的文件夹内顺序没有生效。

## What Changes

- 新增 `PUT /users/@me/server-folders/order`，整体提交文件夹顺序。
- 文件夹 `position` 按提交顺序重排。
- 客户端设置页支持文件夹上移/下移，以及文件夹内服务器上移/下移/移出。
- 服务器栏按 `position` 排列文件夹，并按 `server_names` 顺序展示成员。
- 排序失败回滚并提示。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：文件夹顺序接口。
- `client-platform`：文件夹与成员排序。

## Impact

- **服务端**：`schemas/user.py`、`api/v1/users.py`、pytest。
- **客户端**：`net/api.rs`、`app.rs`、`ui/server_rail.rs`、`ui/settings/pages.rs`、`i18n.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
