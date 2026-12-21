# Proposal

## Why

定时消息浮层展示当前会话的全部待发送任务，但只能逐条点击取消；待发送较多时需要重复操作。

## What Changes

- 定时消息浮层「待发送」标题行新增「全部取消」按钮：逐个调用取消接口，完成后刷新列表并汇总成功/失败提示。
- 新增批量结果文案纯函数（中英文）与测试；离线时提示无法取消。
- 更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `scheduled-messages`：定时消息待发送列表全部取消。

## Impact

- **服务端**：无接口变更（复用既有单条取消接口）。
- **客户端**：`app.rs`、`ui/chat/schedule_dialog.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
