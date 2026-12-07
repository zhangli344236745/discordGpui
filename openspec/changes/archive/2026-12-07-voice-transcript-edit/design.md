# Design

## 接口

`PUT /messages/{id}/transcript` body `{transcript}`：

- 仅 voice 类型；
- 作者或 `MANAGE_MESSAGES`；
- 更新 payload.transcript、version、edited_at；
- 无变化直接返回；
- 广播更新事件。

## 客户端

- 语音卡片新增书签按钮，复用通用收藏接口；
- 有转写时显示「编辑」；
- 编辑状态渲染输入框与保存/取消，回车保存；
- 保存成功后原地更新消息转写。

## 取舍

- 不记录转写编辑历史；
- 不单独做语音收藏表，复用消息书签；
- 群组/私信语音转写编辑暂不开放。
