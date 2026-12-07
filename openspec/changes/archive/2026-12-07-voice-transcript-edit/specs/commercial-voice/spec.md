# Spec Delta

## ADDED Requirements

### Requirement: 语音转写编辑

语音消息作者 SHALL 能修正转写文本。

#### Scenario: 作者编辑

- **WHEN** 作者提交新的转写文本
- **THEN** payload 更新、版本递增并广播

#### Scenario: 管理员编辑

- **WHEN** 有 `MANAGE_MESSAGES` 的成员编辑
- **THEN** 允许保存

#### Scenario: 越权

- **WHEN** 普通成员编辑他人语音
- **THEN** 返回 403

#### Scenario: 非语音消息

- **WHEN** 对文本消息调用转写接口
- **THEN** 返回 400

#### Scenario: 无变化

- **WHEN** 提交与当前相同的文本
- **THEN** 不递增版本

### Requirement: 语音卡片收藏

语音卡片 SHALL 提供收藏入口。

#### Scenario: 收藏语音

- **WHEN** 点击语音卡片收藏按钮
- **THEN** 复用消息书签，加入或移除收藏
