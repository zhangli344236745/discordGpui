# Spec Delta

## ADDED Requirements

### Requirement: 设置最近访问

客户端 SHALL 展示最近访问的设置分类。

#### Scenario: 记录

- **WHEN** 打开设置分类
- **THEN** 该分类进入最近访问队首

#### Scenario: 去重

- **WHEN** 重复访问已有分类
- **THEN** 不产生重复项

#### Scenario: 上限

- **WHEN** 访问超过 4 个分类
- **THEN** 只保留最近 4 个

#### Scenario: 跳转

- **WHEN** 点击最近访问 Chip
- **THEN** 切换到对应分类
