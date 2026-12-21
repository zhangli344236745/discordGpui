# Proposal

## Why

好友页支持标签（在线/待处理/全部/已屏蔽/添加好友），但好友与请求较多时无法按名称或活动状态搜索；成员列表已有搜索，好友页缺少同类入口。

## What Changes

- 好友页顶部新增「搜索好友」输入框，按好友名称或活动状态不区分大小写过滤。
- 搜索同时作用于在线/离线分组、待处理请求（收到/发出）、全部好友分组与已屏蔽名单；各分组计数按过滤结果展示，无匹配显示「没有匹配的好友」/原有空态。
- 新增匹配纯函数、输入订阅与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：好友页搜索好友与好友请求。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/friends.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
