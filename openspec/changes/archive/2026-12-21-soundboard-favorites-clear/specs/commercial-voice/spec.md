# Spec Delta

## ADDED Requirements

### Requirement: 音板收藏清空

客户端 SHALL 在音板面板提供一键清空全部已收藏音效的操作。

#### Scenario: 清空收藏

- **WHEN** 用户在「收藏」快捷区点击「清空收藏」
- **THEN** 收藏列表被清空并持久化，收藏区隐藏且「仅看收藏」筛选自动关闭，恢复显示全部音效

#### Scenario: 再次收藏

- **WHEN** 清空后用户点击任意音效的 ☆
- **THEN** 该音效重新加入收藏，收藏区与仅看收藏筛选可正常使用
