# Proposal

## Why

「翻译时隐藏原文」只存在本机偏好，换设备后设置丢失；与翻译目标语言不一致。

## What Changes

- `user_settings` 新增 `translation_hide_original`。
- 翻译偏好接口 GET/PATCH 同时返回/接受 target 与 hide_original。
- 客户端打开语言设置时同步两项，切换开关立即 PATCH。
- 失败保留本地值并提示。
- 新增迁移与接口测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：翻译隐藏原文同步。
- `client-platform`：翻译隐藏原文跨设备。

## Impact

- **服务端**：`models/user.py`、`schemas/user.py`、`api/v1/users.py`、迁移、pytest。
- **客户端**：`net/api.rs`、`app.rs`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
