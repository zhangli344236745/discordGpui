# Design

## 状态

`voice_manager_open`、`voice_manager_selected: HashSet<message_id>`。

## 操作

- 批量转写：逐条调用现有 STT 接口；
- 复制转写：本地拼接作者、时长、转写；
- 标记重要：逐条合并标签后调用标签接口；
- 失败沿用单条错误提示。

## 取舍

- 不做跨会话批量；
- 不做批量删除，避免消息下标与线程引用失效；
- 不持久化选择状态。
