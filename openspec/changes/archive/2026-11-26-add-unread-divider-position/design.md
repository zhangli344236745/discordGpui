# Design

## Context

客户端已有 `channel.unread` / `dm.unread` 与未读分隔线，但：

- `select_channel`、`open_dm` 会立即标记已读，分隔线随即消失；
- `ChannelDto.last_read_message_id` 未被客户端保存；
- 分隔线位置用 `总条数 - 未读数`，加载更早消息后会向前漂移。

## Goals / Non-Goals

**Goals：** 打开会话先看到上次读到的位置；分隔线位置稳定；一键定位第一条未读。

**Non-Goals：** 已读回执动画、按消息批次折叠、本地缓存未读 id 到磁盘。

## Decisions

- `DiscordApp.last_read_ids: HashMap<会话键, 消息 id>`：启动时从 `ChannelDto` 填充，
  `CHANNEL_READ` / `DM_READ` 事件与本地已读时更新；私信键统一为 `dm:显示名`。
- 纯函数 `divider_position(ids, unread, last_read)` 决定分隔线：
  1. 找到最后已读 id → 插在其后；
  2. 未找到且窗口首条更新 → 整个窗口都是未读，插在 0；
  3. 未找到且窗口更旧 → 不插（未读在更早分页）；
  4. 无私信 id → 按未读条数倒推。
- 打开会话：`position_after_open` 依次尝试待定位搜索结果 → 未读分隔线 → 底部；
  不再调用立即已读。
- 已读时机：滚轮到底（`on_scroll` + `is_at_bottom`）、点击分隔线「跳到最新」、
  发送消息；已读时记录最后消息 id 并上报 `POST /channels/{id}/read` 或 DM 已读接口。
- 滚动下标：`scroll_index_for_message` / `scroll_index_for_divider` 复刻渲染顺序
  （加载更早按钮、分组间距、分隔线），供搜索定位与分隔线定位共用。
- MESSAGE_CREATE：当前会话且已在底部 → 标记已读；否则增加该频道/私信未读角标。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 未滚动但内容不足一屏时未读不消失 | 提供「定位 / 跳到最新」，点击即已读 |
| 服务端未读与本地累加短暂不一致 | 结构刷新以服务端 `unread-counts` 覆盖 |
| 私信首次打开没有已读 id | 退化为按条数定位，首次已读后写入 id |
