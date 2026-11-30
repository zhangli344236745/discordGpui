# Spec Delta

## ADDED Requirements

### Requirement: 群组信息管理

系统 SHALL 支持群主改名、成员加人、群主移除成员、成员自己退出；总人数 MUST ≤10。
群主退出时 MUST 转移群主，空群 MUST 删除。

#### Scenario: 改名

- **WHEN** 群主修改群名
- **THEN** 所有成员收到更新，列表与标题显示新名称

#### Scenario: 非群主改名

- **WHEN** 普通成员尝试改名
- **THEN** 返回 404，不修改

#### Scenario: 加人

- **WHEN** 成员添加一位好友且未超上限
- **THEN** 新成员收到群更新并出现在列表

#### Scenario: 群主退出

- **WHEN** 群主退出且仍有其他成员
- **THEN** 群主转移给最早加入的成员，群保留

#### Scenario: 最后一人退出

- **WHEN** 最后一位成员退出
- **THEN** 群被删除

#### Scenario: 被移除

- **WHEN** 群主移除某成员
- **THEN** 该成员收到 `GROUP_DM_REMOVE`，列表移除该群

### Requirement: 群组附件

群组消息 SHALL 支持附件；发送 MUST 绑定本人已上传且未占用的附件，序列化 MUST 返回附件列表。

#### Scenario: 发送图片

- **WHEN** 成员发送带图片附件的群消息
- **THEN** 消息类型为 attachment，所有成员可看到附件卡与缩略图

#### Scenario: 仅附件

- **WHEN** 正文为空但带附件
- **THEN** 消息允许发送

#### Scenario: 非法附件

- **WHEN** 附件属于他人或已绑定
- **THEN** 忽略该附件，消息仍可发送（若无内容与附件则拒绝）
