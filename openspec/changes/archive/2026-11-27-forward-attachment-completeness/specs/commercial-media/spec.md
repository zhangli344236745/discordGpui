# Spec Delta

## ADDED Requirements

### Requirement: 转发保留附件

频道消息转发到频道时，系统 SHALL 复制原消息的全部附件（含缩略图）到独立存储 key，并在转发消息
上创建新的附件记录；原消息或其附件后续变化 MUST NOT 影响已转发的副本。

#### Scenario: 转发带图消息

- **WHEN** 转发一条含 1 个 PNG 附件的频道消息到另一频道
- **THEN** 转发消息返回 `attachments` 含 1 项，`id` 与原附件不同、文件名相同，url 指向新文件

#### Scenario: 源附件缺失

- **WHEN** 原附件文件在存储中已不存在
- **THEN** 转发仍然成功，仅跳过该附件，正文与其它附件正常

#### Scenario: 原消息变化

- **WHEN** 原消息被删除或原附件被清理
- **THEN** 转发消息的附件仍可通过其 url 访问

#### Scenario: 多附件

- **WHEN** 原消息含多个附件
- **THEN** 全部复制并以相同顺序返回，`payload.forward_attachment_count` 等于复制数量

### Requirement: 转发保留投票语义

转发带投票的消息时，系统 SHALL 深拷贝题目、选项、多选与结束状态，MUST NOT 复制任何选票，
转发结果是零票的新投票。

#### Scenario: 转发投票

- **WHEN** 原投票已有 1 票并被转发
- **THEN** 转发消息的 `poll.total_votes=0`，选项顺序与文案一致，原投票仍为 1 票

#### Scenario: 结束状态

- **WHEN** 原投票已结束
- **THEN** 转发出的新投票同样为已结束，不能再投票

### Requirement: 转发保留贴纸/GIF

转发消息 SHALL 保留来源 `payload` 中的 `sticker` 与 `gif` 字段，使客户端继续渲染对应卡片。

#### Scenario: 贴纸消息

- **WHEN** 转发 `payload.sticker` 非空的频道消息
- **THEN** 转发消息的 payload 含相同 sticker，客户端显示贴纸卡

#### Scenario: 私信目标限制

- **WHEN** 转发带附件的消息到私信
- **THEN** 正文与贴纸/GIF 正常转发，附件不出现；该限制在文档中说明
