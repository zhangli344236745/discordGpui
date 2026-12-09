# Proposal

## Why

论坛帖子/话题、发现页、群组信息与创建弹窗仍以中文为主，English 用户在这些主要页面会看到大量中文。

## What Changes

- 论坛：
  - 新建帖子、标题/正文、标签、排序、置顶/解锁/锁定；
  - 回帖数、相对时间、空状态与锁定提示。
- 话题面板：标题、发送提示、空状态。
- 发现页：
  - 推荐、分类、筛选/计数、成员数、所有者；
  - 加入/已加入、加载更多、无结果；
  - 服务器规则、成员预览、试读频道预览。
- 群组信息与创建：群公告、成员权限、自定义角色、创建群组私信等。
- 补充动态计数与相对时间模板。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：论坛与发现页英文化（第五批）。

## Impact

- **客户端**：`src/i18n.rs`、`src/ui/forum.rs`、`src/ui/chat/thread_panel.rs`、`src/ui/discover.rs`、`src/ui/chat/group_info.rs`、`src/ui/chat/group_create.rs`。
- **服务端**：无改动。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`（英文界面）、`scripts/voice-e2e.sh`、`pytest`、`openspec validate --all --strict`。
