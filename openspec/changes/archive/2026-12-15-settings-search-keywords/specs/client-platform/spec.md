# Spec Delta

## ADDED Requirements

### Requirement: 设置搜索关键词

客户端 SHALL 用标题与功能关键词搜索设置分类。

#### Scenario: 中文功能词

- **WHEN** 输入「免打扰」
- **THEN** 命中通知分类

#### Scenario: 英文功能词

- **WHEN** 输入 translate
- **THEN** 命中语言分类

#### Scenario: 跨语言

- **WHEN** English UI 输入中文关键词
- **THEN** 仍能命中对应分类

#### Scenario: 无匹配

- **WHEN** 输入不存在的词
- **THEN** 分类列表为空

#### Scenario: 空查询

- **WHEN** 清空搜索
- **THEN** 显示全部分类
