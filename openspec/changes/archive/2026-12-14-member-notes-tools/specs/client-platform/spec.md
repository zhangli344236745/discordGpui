# Spec Delta

## ADDED Requirements

### Requirement: 审核备注搜索与复制

客户端 SHALL 支持筛选并复制审核备注。

#### Scenario: 搜索

- **WHEN** 输入关键词
- **THEN** 列表按正文或作者实时过滤

#### Scenario: 无匹配

- **WHEN** 没有匹配项
- **THEN** 显示无匹配提示

#### Scenario: 复制

- **WHEN** 点击「复制 CSV」
- **THEN** 当前筛选结果以 CSV 写入剪贴板

#### Scenario: 空结果

- **WHEN** 没有可复制备注
- **THEN** 显示提示且不写入空表头
