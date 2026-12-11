# Spec Delta

## ADDED Requirements

### Requirement: 历史记录 CSV 导出

客户端 SHALL 支持导出通话与语音频道记录。

#### Scenario: 通话记录

- **WHEN** 点击通话记录「导出 CSV」
- **THEN** 生成含类型、方向、结果、时长与时间的 CSV

#### Scenario: 语音记录

- **WHEN** 点击语音记录「导出 CSV」
- **THEN** 生成含服务器、频道、加入时间与时长的 CSV

#### Scenario: 空数据

- **WHEN** 没有记录
- **THEN** 提示暂无可导出内容

#### Scenario: 转义

- **WHEN** 名称包含逗号、引号或换行
- **THEN** 按 CSV 规则转义

#### Scenario: 提示

- **WHEN** 导出成功或失败
- **THEN** 面板内显示路径或错误
