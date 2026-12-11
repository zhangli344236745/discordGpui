# Design

- `Member.roles` 为静态角色名切片，保持 `Member: Copy`。
- 水合时解析全部 `role_ids`，`role` 仍保留首个角色供旧逻辑使用。
- 持久化 `MemberOwned` 增加 roles 字符串数组，转换时泄漏为静态切片。
- 资料卡优先展示 roles，空列表回退主角色/「成员」。
