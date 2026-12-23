# Proposal

## Why

用户设置「隐私与安全」页的「已登录设备」列表只能逐条浏览，会话较多时无法按设备或 IP 快速定位。

## What Changes

- 「已登录设备」列表上方新增「搜索已登录设备」输入框，按设备名称或 IP 不区分大小写过滤。
- 无匹配时显示「没有匹配的已登录设备。」；撤销仍作用于原索引对应的会话。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-identity`：已登录设备列表搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
