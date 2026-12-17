# Design

## 服务端

- `PERMISSIONS` 增加 `REQUEST_TO_SPEAK`；`BASE_PERMISSIONS` 加入该权限，使默认成员仍可申请上麦；角色 deny 或频道覆盖 deny 可禁止。
- `request_to_speak`：先判断是否已在 speaker 席位（幂等返回 204），否则校验当前频道有效权限包含 `REQUEST_TO_SPEAK`，否则 403。
- `promote_speaker`：允许 `stage.started_by == user.id` 或有效权限包含 `MANAGE_CHANNELS`；设置 role（speaker/audience）并同步 LiveKit 轨静音。

## 客户端

- 权限清单/角色模板/种子同步第 18 项：管理员/版主允许，只读拒绝，成员继承（基线允许）。
- Stage 页面：
  - 主持人（`started_by == me`）可对听众显示「邀请发言」，对发言人（非本人）显示「降为听众」，对上麦申请显示「允许发言」与「拒绝」。
  - `promote_stage_member` 捕获请求错误并写入 `stage_notice`，成功后清空提示并刷新 Stage。
  - `request_stage_speak` 捕获 403 等错误并显示提示，不再无条件提示成功。
