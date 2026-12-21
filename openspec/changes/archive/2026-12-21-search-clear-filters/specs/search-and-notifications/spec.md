# Spec Delta

## ADDED Requirements

### Requirement: 搜索清除全部高级过滤条件

客户端 SHALL 在搜索中心提供一键移除全部已应用高级过滤条件并保留普通关键词的操作。

#### Scenario: 保留关键词清除过滤

- **WHEN** 搜索词为“部署 from:me has:image pinned:true”且用户点击「清除全部」
- **THEN** 搜索框变为“部署”，高级过滤 chips 清空，并按关键词重新执行搜索

#### Scenario: 仅过滤条件

- **WHEN** 搜索词只包含高级操作符且用户点击「清除全部」
- **THEN** 搜索框清空，结果列表清空并回到空查询状态
