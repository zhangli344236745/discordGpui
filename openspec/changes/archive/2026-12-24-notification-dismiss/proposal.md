# Proposal

## Why

通知中心只能逐条标记未读/已读、静音来源或清除全部已读通知，无法只移除某一条不再需要的通知。

## What Changes

- 每条通知右侧新增「移除」操作，仅隐藏该条本地通知，不影响其他通知、已读状态与静音规则。
- 新增去重加入已移除集合的纯函数与测试；未读数随隐藏同步减少。
- 更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `search-and-notifications`：通知中心单条通知移除。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/chat/inbox_panel.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
