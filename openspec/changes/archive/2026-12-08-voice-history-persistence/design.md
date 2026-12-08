# Design

## 数据

- `VoiceHistoryRecord { server, channel, joined_at, duration_secs }` 放在 `data/models.rs`，派生 Serialize/Deserialize。
- `Snapshot.voice_history` 使用 `#[serde(default)]`，旧快照反序列化为空数组。
- 载入时截断到 30 条，保持与运行时上限一致。

## 生命周期

- 离开或切换语音频道时写入记录；`autosave` 随快照落盘。
- 记录按服务器名 + 频道名过滤展示；服务器或频道删除后旧记录不显示。
- 清空当前频道只影响该频道记录。

## 兼容

- 不新增数据库迁移；纯客户端本地数据。
- 与私信 `call_history` 的持久化方式一致。
