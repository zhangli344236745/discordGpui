# Design

## 数据

- `CallRecord` 新增：
  - `kind: String`（`dm` / `group`，旧记录空串按 dm）；
  - `duration_secs: u64`；
  - `group_id: Option<String>`。
- 所有新字段 `#[serde(default)]`，旧快照可直接反序列化。
- 记录仍写入 `Snapshot.call_history`，最多 30 条。

## 生命周期

- `begin_group_call_record` 在 start/join 成功且媒体接通后设置群组 ID、名称、语音/视频与开始时间。
- `record_group_call` 在 `stop_group_voice` 中调用；该函数覆盖主动离开、结束通话与远端结束事件。
- 记录时长 = 接通到停止的墙钟时间。

## UI

- 通话记录面板按 `kind` 区分：
  - 私信保持原样；
  - 群组使用 Users 图标与「群组 · …」标签，显示停留时长。
- 点击群组记录打开对应群组；私信仍一键回拨。
- 群组通话浮窗标题行新增「记录」入口。

## 取舍

- 群组通话的接听/拒绝邀请不单独建记录，只记录实际参与的通话。
- 不展示通话参与者快照，避免记录膨胀。
