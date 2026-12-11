# Design

- `audit.log` 已有 target 参数，逐步为关键操作传入关联 ID。
- 客户端保存 target，审计搜索匹配 actor/action/detail/target。
- 本轮覆盖角色与成员操作；频道/邀请目标后续可继续补。
