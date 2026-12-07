# Spec Delta

## ADDED Requirements

### Requirement: 语音播放列表

语音消息 SHALL 支持加入顺序播放列表。

#### Scenario: 加入列表

- **WHEN** 点击语音卡片「加入列表」
- **THEN** 该语音进入列表，空列表时立即播放

#### Scenario: 自动续播

- **WHEN** 当前语音播放结束
- **THEN** 自动播放列表中的下一条

#### Scenario: 去重

- **WHEN** 同一条语音重复加入
- **THEN** 列表不产生重复项

#### Scenario: 下一首

- **WHEN** 点击「下一首」
- **THEN** 跳过当前项并播放后一条

#### Scenario: 清空

- **WHEN** 点击「清空」
- **THEN** 列表清空，当前播放不被强制停止

#### Scenario: 状态条

- **WHEN** 列表非空
- **THEN** 显示数量、当前标签与控制按钮
