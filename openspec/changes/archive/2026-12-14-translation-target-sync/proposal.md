# Proposal

## Why

翻译目标语言只存在本机偏好，换设备后需要重新设置；多设备用户无法保持一致。

## What Changes

- `user_settings` 新增 `translation_target`。
- 新增 `GET/PATCH /users/@me/translation-target`。
- 打开语言设置时拉取服务端值并覆盖本地。
- 修改目标时立即同步，失败提示但保留本地值。
- 新增迁移与接口测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：翻译目标语言同步。
- `client-platform`：翻译目标同步与失败提示。

## Impact

- **服务端**：`models/user.py`、`schemas/user.py`、`api/v1/users.py`、迁移、pytest。
- **客户端**：`net/api.rs`、`app.rs`、`ui/settings/pages.rs`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
