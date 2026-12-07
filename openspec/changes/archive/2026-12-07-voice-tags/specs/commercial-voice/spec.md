# Spec Delta

## ADDED Requirements

### Requirement: 语音消息标签

语音消息 SHALL 支持最多 4 个语义标签。

#### Scenario: 添加标签

- **WHEN** 作者选择「重要」
- **THEN** payload.tags 包含该标签并广播更新

#### Scenario: 移除标签

- **WHEN** 作者再次点击已选标签
- **THEN** 标签从列表移除

#### Scenario: 数量限制

- **WHEN** 已有 4 个标签仍添加
- **THEN** 客户端提示上限，服务端最多保留 4 个

#### Scenario: 长度限制

- **WHEN** 标签超过 12 字
- **THEN** 返回 400

#### Scenario: 非语音消息

- **WHEN** 对文本消息设置标签
- **THEN** 返回 400

#### Scenario: 越权

- **WHEN** 普通成员修改他人语音标签
- **THEN** 返回 403

#### Scenario: 展示

- **WHEN** 语音消息有标签
- **THEN** 卡片显示对应 chips
