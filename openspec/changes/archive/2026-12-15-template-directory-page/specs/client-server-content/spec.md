# Spec Delta

## ADDED Requirements

### Requirement: 探索页模板目录

客户端 SHALL 在探索页提供模板目录。

#### Scenario: 切换模式

- **WHEN** 点击「模板」
- **THEN** 展示公开模板卡片

#### Scenario: 搜索

- **WHEN** 输入关键词
- **THEN** 按名称或说明过滤已加载模板

#### Scenario: 使用

- **WHEN** 点击「用模板创建」
- **THEN** 打开新建弹层并填入模板码、展示结构预览

#### Scenario: 空结果

- **WHEN** 没有匹配模板
- **THEN** 显示空状态与重试提示

#### Scenario: 加载

- **WHEN** 首次进入模板模式
- **THEN** 展示加载状态并拉取最多 50 条
