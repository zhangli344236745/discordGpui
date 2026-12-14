# Proposal

## Why

服务器文件夹只有名称与成员，无法用颜色区分用途；Discord 的文件夹颜色是快速识别分组的主要视觉线索。

## What Changes

- `server_folders` 新增 `color`（0–0xFFFFFF，默认 #5865F2）。
- 新建接口可选 `color`，修改接口支持 `color`。
- 客户端文件夹卡片与设置页保存颜色并跨设备同步。
- 服务器栏文件夹标题使用文件夹色作为底色，卡片边框同步颜色。
- 设置页新增颜色色板，即时保存，失败回滚。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：文件夹颜色字段。
- `client-platform`：文件夹颜色展示与选择。

## Impact

- **服务端**：`models/user.py`、`schemas/user.py`、`api/v1/users.py`、迁移、pytest。
- **客户端**：`data/models.rs`、`data/persist.rs`、`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_rail.rs`、`ui/settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
