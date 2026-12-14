# Proposal

## Why

服务器数量增加后，服务器栏只能平铺展示，无法按用途分组；Discord 的文件夹是高频组织能力，当前完全缺失。

## What Changes

- 新增 `server_folders` 表：名称、折叠状态、顺序与成员服务器 ID。
- 新增 `/users/@me/server-folders` 列表 / 新建 / 修改 / 删除接口。
- 一个服务器只属于一个文件夹；加入新文件夹时从旧文件夹移除。
- 客户端服务器栏按文件夹分组渲染，文件夹可折叠。
- 用户设置新增「服务器文件夹」页：新建、重命名、折叠、删除、勾选服务器。
- 文件夹与折叠状态跨设备同步；离线保留本地快照。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：服务器文件夹同步。
- `client-platform`：服务器栏文件夹分组与设置页。

## Impact

- **服务端**：`models/user.py`、`models/__init__.py`、`schemas/user.py`、`api/v1/users.py`、迁移、pytest。
- **客户端**：`data/models.rs`、`data/persist.rs`、`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_rail.rs`、`ui/server_folder_dialog.rs`、`ui/settings/*`、`i18n.rs`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
