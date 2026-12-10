# Proposal

## Why

消息工具、论坛与发现页仍有条件分支里的静态中文和动态模板未接入翻译；英文界面会出现「已加入」「置顶」「N 条回复」等中文。

## What Changes

- 消息工具与聊天面板动态文案：
  - 定时消息预览、群组成员数；
  - 转发目标/来源、搜索空状态、已读人数；
  - 频道权限、置顶、收藏、快捷切换、投票、编辑历史；
  - 收件箱筛选/未读/清除已读、话题回复数。
- 条件分支静态文案：命令分类、群公告、话题、转写状态、定时输入提示。
- 论坛：空状态、置顶/锁定、正文占位、回帖数。
- 发现页：分类 Chip、加载更多、加入状态、服务器规则、成员/所有者摘要。
- 补充英文词条与回归守卫。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：消息工具、论坛与发现页文案英文化。

## Impact

- **客户端**：`src/ui/chat/*`、`src/ui/forum.rs`、`src/ui/discover.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
