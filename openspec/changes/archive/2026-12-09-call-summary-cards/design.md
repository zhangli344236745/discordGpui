# Design

## 服务端

- 私信：`decline` 与 `hangup` 在提交前调用 `_post_call_summary`。
- 群组：通话结束（主动 end、最后一人 leave、移除参与者导致结束）写入摘要。
- 摘要消息：
  - `msg_type="call"`；
  - `client_nonce="call-summary:<call_id>"` 防重复；
  - `content` 为「语音通话/群组视频通话」，供会话预览；
  - payload：`call_id/kind/outcome/duration_secs/participants`。
- 时长从通话创建到结束（秒）；时区不一致时退回 0。
- 私信通过 `MESSAGE_CREATE` 推给双方；群组通过 `GROUP_DM_MESSAGE_CREATE` 推给成员。
- 不新增表与迁移。

## 客户端

- `Message` 新增 `call: Option<CallSummary>`，快照镜像同步字段。
- hydrate 在频道、私信、群组三种消息中解析 `type=call`。
- 卡片隐藏原正文，避免「语音通话」重复显示。
- 回拨：
  - 群组：已有通话则加入，否则发起同类型通话；
  - 私信：对当前会话发起同类型呼叫。

## 取舍

- 未接超时（timeout）暂不写摘要，后续可在过期任务中补充。
- 参与者只存名称/颜色，不存头像快照。
