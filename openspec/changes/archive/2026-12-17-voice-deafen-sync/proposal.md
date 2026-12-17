# Proposal

## Why

语音面板与底栏的 Deafen（耳机）开关目前只改变本地 UI 与偏好，没有真正关闭远端音频输出，也没有把 deaf 状态同步给服务端与其他参与者；与 Discord 的 Deafen 行为不一致，属于我们刚评估出的最高优先级语音缺口。

## What Changes

- 客户端语音引擎新增 `SetDeafen(bool)`：开启后停止播放所有远端音频轨道，之后订阅的新远端音频也保持禁用；关闭后仅恢复未被逐用户本地静音的轨道。
- 局部静音与 Deafen 正交：Deafen 期间单独切换某人的本地静音仍会记录，Deafen 关闭后按本地静音集合恢复；Deafen 开启时新静音/取消静音不会漏音。
- 底栏耳机开关切换时驱动引擎、持久化既有偏好，并在加入语音/重建引擎时重新下发 Deafen 状态。
- `voice_participants` 与 `group_call_participants` 新增 `deaf` 布尔字段及迁移。
- `PUT /voice/{room}/me` 接受 `deaf`；群组通话 `PATCH /group-dms/{id}/call/state` 接受 `deaf`，接口返回同步 `deaf`。
- 语音频道参与者列表显示本人/其他参与者已 Deafen 状态；群组通话参与者行显示 deaf 图标。
- 新增中英文文案并更新接口文档、roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：Deafen 真实静音、后端状态同步与客户端展示。

## Impact

- **服务端**：`models/community.py`、`models/message.py`、`api/v1/voice.py`、`api/v1/group_dms.py`、迁移、pytest。
- **客户端**：`voice/mod.rs`、`net/api.rs`、`net/dto.rs`、`data/models.rs`、`app.rs`、`ui/user_footer.rs`、`ui/voice_room.rs`、`ui/chat/group_call_panel.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`、`docs/roadmap.md`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
