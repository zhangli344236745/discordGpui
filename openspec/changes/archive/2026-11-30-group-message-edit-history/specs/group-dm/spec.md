# Spec Delta

## MODIFIED Requirements

### Requirement: 群消息编辑与删除

作者 SHALL 能编辑群消息；作者或群主 SHALL 能删除。编辑 MUST 更新 `edited_at` 并保存旧正文，删除 MUST 通知所有成员；客户端 MUST 按权限展示删除入口。

#### Scenario: 编辑

- **WHEN** 作者修改正文
- **THEN** 其他成员收到更新，消息显示新正文与「已编辑」，旧正文进入历史

#### Scenario: 非作者编辑

- **WHEN** 其他成员尝试编辑
- **THEN** 返回 404

#### Scenario: 删除

- **WHEN** 作者或群主删除消息
- **THEN** 所有成员收到删除事件，消息从列表移除

#### Scenario: 查看编辑历史

- **WHEN** 成员打开已编辑消息的历史
- **THEN** 客户端拉取并倒序展示历次编辑前的正文与时间

#### Scenario: 历史上限

- **WHEN** 消息未被编辑
- **THEN** 历史接口返回空数组，菜单不显示「编辑历史」

#### Scenario: 群主删除入口

- **WHEN** 群主查看他人消息菜单
- **THEN** 显示「删除消息」；普通成员查看他人消息时不显示

#### Scenario: 非成员查看历史

- **WHEN** 非群成员请求编辑历史
- **THEN** 返回 404
