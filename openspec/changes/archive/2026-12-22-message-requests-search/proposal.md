# Proposal

## Why

消息请求面板只能按待处理/已接受/已忽略筛选，请求较多时无法按发送者或消息预览快速定位。

## What Changes

- 消息请求面板顶部新增「搜索消息请求」输入框，按发送者或消息预览不区分大小写过滤当前筛选下的请求，并同步状态 chip 计数。
- 无匹配时显示「没有匹配的请求」，有搜索词时不改变原状态筛选语义。
- 新增请求匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `direct-messaging`：消息请求面板关键词搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/message_requests_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
