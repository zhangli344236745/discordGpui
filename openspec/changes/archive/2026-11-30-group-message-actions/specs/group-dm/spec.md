# Spec Delta

## ADDED Requirements

### Requirement: 群消息回应

群成员 SHALL 能对群消息添加/取消回应；消息序列化 MUST 返回每个回应的数量与当前用户状态。

#### Scenario: 添加回应

- **WHEN** 成员对群消息点 👍
- **THEN** 所有成员收到回应事件，消息显示 1 个 👍，操作者为选中态

#### Scenario: 取消回应

- **WHEN** 同一成员再次点击
- **THEN** 回应移除，其他成员同步

### Requirement: 群消息编辑与删除

作者 SHALL 能编辑群消息；作者或群主 SHALL 能删除。编辑 MUST 更新 `edited_at`，删除 MUST 通知所有成员。

#### Scenario: 编辑

- **WHEN** 作者修改正文
- **THEN** 其他成员收到更新，消息显示新正文与「已编辑」

#### Scenario: 非作者编辑

- **WHEN** 其他成员尝试编辑
- **THEN** 返回 404

#### Scenario: 删除

- **WHEN** 作者或群主删除消息
- **THEN** 所有成员收到删除事件，消息从列表移除

### Requirement: 群消息回复

群消息 SHALL 支持回复；发送时携带 `reply_to`，客户端展示引用条。

#### Scenario: 回复群消息

- **WHEN** 成员回复某条群消息
- **THEN** 新消息带引用条，点击可定位原消息（同列表内）
