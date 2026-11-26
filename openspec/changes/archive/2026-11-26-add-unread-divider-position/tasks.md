# Tasks

## 1. 数据

- [x] 1.1 hydrate 保存各频道 `last_read_message_id`
- [x] 1.2 `CHANNEL_READ` / `DM_READ` 与本地已读更新 `last_read_ids`
- [x] 1.3 纯函数 `divider_position` 与单测

## 2. 行为

- [x] 2.1 打开会话不再立即已读，先定位未读分隔线
- [x] 2.2 滚动到底、点击「跳到最新」时标记已读并上报
- [x] 2.3 新消息按「是否在底部 / 是否当前会话」决定已读或累加未读

## 3. UI

- [x] 3.1 滚动下标纳入加载更早按钮、分组间距与分隔线
- [x] 3.2 右下角浮标改为「N 条未读 · 定位」
- [x] 3.3 分隔线胶囊保留「跳到最新」

## 4. 验证

- [x] 4.1 `cargo test` 通过（新增分隔线位置单测）
- [x] 4.2 `client-e2e.sh` 13 项不回归
- [x] 4.3 `openspec validate add-unread-divider-position --strict` 通过
