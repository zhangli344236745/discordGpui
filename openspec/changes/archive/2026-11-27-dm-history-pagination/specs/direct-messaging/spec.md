# Spec Delta

## ADDED Requirements

### Requirement: 私信历史分页

客户端 SHALL 支持私信向更早历史分页；服务端 MUST 按 `before` 返回上一页并给出 `has_more`。

#### Scenario: 继续加载

- **WHEN** 私信存在更早消息且用户点击「加载更早」
- **THEN** 以当前最早消息 id 拉取上一页，按时间顺序前插并去重

#### Scenario: 取完

- **WHEN** 服务端返回 `has_more=false`
- **THEN** 不再显示加载按钮，也不重复请求

#### Scenario: 打开会话

- **WHEN** 首次打开私信
- **THEN** 最近 50 条加载完成，同时记录是否还有更早历史

### Requirement: 私信驻留上限

私信 SHALL 与频道一致限制常驻消息数量；裁剪 MUST 只发生在贴底时，且历史可重新加载。

#### Scenario: 贴底裁剪

- **WHEN** 私信消息超过 600 条且用户位于底部时收到新消息
- **THEN** 裁剪最旧消息，`dm_has_more=true`，视图贴底

#### Scenario: 向上翻阅

- **WHEN** 用户正在查看较早私信
- **THEN** 不裁剪，避免视口跳动
