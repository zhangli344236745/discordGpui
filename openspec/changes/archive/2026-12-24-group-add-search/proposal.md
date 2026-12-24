# Proposal

## Why

群组信息面板的「添加成员」候选好友列表只能逐条浏览，好友较多时无法按名称或活动状态快速找到要邀请的好友。

## What Changes

- 添加成员候选列表上方新增「搜索好友」输入框，复用好友匹配规则（名称或活动状态，不区分大小写）。
- 无匹配时显示「没有匹配的好友」；点击「+ 添加」仍按好友用户 ID 生效。
- 更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `group-dm`：群组添加成员候选好友搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/chat/group_info.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
