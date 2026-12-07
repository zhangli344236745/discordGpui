# Spec Delta

## ADDED Requirements

### Requirement: 语音消息批量管理

会话 SHALL 提供语音消息批量操作面板。

#### Scenario: 打开面板

- **WHEN** 当前会话存在语音消息
- **THEN** 显示「语音管理」入口与数量

#### Scenario: 多选

- **WHEN** 点击语音行复选框
- **THEN** 该项加入或移出选择

#### Scenario: 全选

- **WHEN** 点击「全选/清空」
- **THEN** 所有语音被选中或全部取消

#### Scenario: 批量转写

- **WHEN** 选中多条并点击「批量转写」
- **THEN** 逐条提交转写请求

#### Scenario: 复制转写

- **WHEN** 点击「复制转写」
- **THEN** 选中语音的作者、时长与转写复制到剪贴板

#### Scenario: 标记重要

- **WHEN** 点击「标记重要」
- **THEN** 选中语音追加「重要」标签，最多 4 个

#### Scenario: 空选择

- **WHEN** 未选择任何语音执行操作
- **THEN** 提示先选择，不发起请求
