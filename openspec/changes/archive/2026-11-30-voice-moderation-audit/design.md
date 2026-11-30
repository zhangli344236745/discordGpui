# Design

## Context

`audit.log()` 只 add 不 commit，已有类型 server/channel/role/member/invite/emoji/message/boost。语音治理接口已做 `MANAGE_CHANNELS` 校验并通过 RoomService 或投影执行动作。

## Goals / Non-Goals

**Goals：** 每次成功治理都留痕，可在现有审核页按 `voice` 筛选。

**Non-Goals：** 记录失败尝试、记录 RoomService 调用细节、独立的语音审计页面。

## Decisions

- 新增 `KIND_VOICE = "voice"`。
- 权限校验与参与者存在校验通过后，写入一条日志；与投影修改同事务 commit。
- `detail` 使用中文动作 + 目标显示名，`target` 存目标 user_id。
- 动作用映射表转中文，未知动作原样记录。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 日志量增长 | 仅治理操作写入，频率低 |
| 目标用户已注销 | 回退显示 identity |
| 事务失败 | 与状态修改同事务，保持一致 |
