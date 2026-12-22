# Proposal

## Why

客户端在聊天区收到滚动事件时崩溃（SIGABRT），日志显示 `gpui-pre` 列表元素在持有 `RefCell` 可变借用期间回调滚动处理器，处理器又调用 `ListState::is_scrolled_to_end()` 触发 `RefCell already mutably borrowed` panic。

## What Changes

- 聊天列表滚动处理器改为直接使用 `ListScrollEvent` 的 `visible_range`、`count` 与 `is_following_tail` 判断是否位于底部，不再在回调内重入 `ListState`。
- `DiscordApp::on_message_scroll` 改为接收调用方传入的 `at_bottom`，其余滚动位置判断保持不变。
- 新增滚动事件底部判断纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：聊天列表滚动回调避免重入列表状态导致崩溃。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/chat/messages.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
