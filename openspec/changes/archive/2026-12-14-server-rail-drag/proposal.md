# Proposal

## Why

文件夹排序只能靠设置页按钮，服务器归组也要绕到菜单或设置页；服务器栏缺少 Discord 风格的直接拖拽。

## What Changes

- 拖拽文件夹卡片到另一个文件夹卡片，直接调整文件夹顺序。
- 拖拽服务器图标到任意文件夹卡片，把该服务器移入文件夹。
- 拖入时沿用现有互斥逻辑，自动从原文件夹移出。
- 拖拽使用透明拖影，不影响服务器点击切换。
- 排序失败回滚并提示；归组失败同样回滚。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：服务器栏拖拽排序与归组。

## Impact

- **客户端**：`app.rs`（移动到任意下标）、`ui/server_rail.rs`。
- **服务端**：无变更（复用文件夹 PATCH 与排序 PUT）。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
