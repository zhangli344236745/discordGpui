# Proposal

## Why

服务器邀请设置页的「已创建的邀请」列表只能滚动查找，邀请链接较多时无法快速定位某个邀请码、创建者或落地频道。

## What Changes

- 「已创建的邀请」列表上方新增「搜索邀请链接」输入框，按邀请码/链接、创建者或频道不区分大小写过滤。
- 无匹配时显示「没有匹配的邀请链接」；复制与撤销仍作用于原索引对应的邀请。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `client-server-content`：服务器邀请链接列表搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
