# Design

## 服务端

- 私信摘要：
  - `outcome in {accepted, hangup}` 时个人时长 = 通话总时长；
  - `declined/timeout` 为 0。
- 群组摘要：
  - 每位 `GroupCallParticipant` 计算 `left_at or ended_at - joined_at`；
  - 时区不一致时退回 0；
  - 无参与者记录时用发起人与总时长兜底。
- payload 参与者字段新增 `duration_secs`，旧客户端忽略未知字段。

## 客户端

- `CallSummaryParticipant` 新增 `duration_secs`，hydrate 解析。
- 卡片展示「姓名 · 2 分 5 秒」；0 秒只显示姓名。
- 点击仍打开资料卡，时长只是展示文本。
