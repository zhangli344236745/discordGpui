# Design

## Context

现渲染每帧为全部消息构建元素与文本布局。GPUI `list` 只构建可见项，但行回调只拿到
`(usize, &mut Window, &mut App)`；实测在回调内 `WeakEntity<DiscordApp>::update` 可用
（列表在父视图 render 返回后布局，实体租约已释放），因此可复用现有行构建逻辑。

## Goals / Non-Goals

**Goals：** 只构建可见行；增删消息不跳滚动；打开会话/未读/搜索定位仍准确。

**Non-Goals：** 双列/图片自适应布局、消息高度缓存持久化、跨会话列表复用。

## Decisions

- **底部对齐 + Tail 语义**：`ListAlignment::Bottom` 保证短列表贴底；追加后若原本在底部则继续贴底。
- **行内聚合**：未读分隔线与分组间距并入消息行，列表下标 == 消息下标，简化定位。
- **增量同步**：
  - 首尾 id 相同、条数增加 → 尾部 `splice`；
  - 尾部相同、条数增加 → 头部 `splice`（加载更早）；
  - 尾部相同、条数减少 → 头部 `splice` 删除（裁剪）；
  - 其余结构变化 → `reset`；
  - 同条数最后 id 变化 → 替换最后一项（乐观 → 服务端）。
- **重新测量**：编辑、链接预览、回应等改变行高时对单项 `remeasure_items`。
- **定位延后**：`pending_chat_reveal` 在列表条数同步后应用，避免用旧下标；
  pending 期间禁止自动已读。
- **搜索**：过滤后的可见下标数组作为列表数据源；列表 key 含查询词，切换查询即 reset。
- **启动 has_more**：boot 传递 `active_has_more`，避免重启后历史按钮消失。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 行高变化导致错位 | 更新事件单项 remeasure；结构性变化 reset |
| 滚动定位在旧条数上执行 | pending reveal 延后到同步后 |
| 误标已读 | pending reveal 期间跳过已读 |
| 列表回调内更新实体 | 已实测可行；不在回调内 notify |
| 搜索过滤下标映射 | 单独 visible 数组 + key 含查询 |
