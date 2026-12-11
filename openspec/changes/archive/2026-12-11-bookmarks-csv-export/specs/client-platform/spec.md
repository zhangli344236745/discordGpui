# Spec Delta

## ADDED Requirements

### Requirement: 书签 CSV 导出

客户端 SHALL 支持导出消息书签。

#### Scenario: 导出

- **WHEN** 点击书签面板「导出 CSV」
- **THEN** 生成当前筛选书签的 CSV

#### Scenario: 搜索

- **WHEN** 已有搜索关键词
- **THEN** 只导出匹配书签

#### Scenario: 空数据

- **WHEN** 没有书签
- **THEN** 提示没有可导出内容

#### Scenario: 转义

- **WHEN** 正文含逗号、引号或换行
- **THEN** 按 CSV 规则转义
