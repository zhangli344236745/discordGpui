# Spec Delta

## ADDED Requirements

### Requirement: 收藏频道排序

客户端 SHALL 支持调整收藏频道顺序。

#### Scenario: 添加

- **WHEN** 收藏新频道
- **THEN** 追加到收藏末尾

#### Scenario: 上移下移

- **WHEN** 在频道菜单点击收藏上移/下移
- **THEN** 在该服务器收藏内交换位置并保存

#### Scenario: 侧栏顺序

- **WHEN** 展示收藏区
- **THEN** 按保存的顺序显示

#### Scenario: 部分重排

- **WHEN** 只提交当前服务器的收藏 ID
- **THEN** 服务端按提交顺序更新这些收藏

#### Scenario: 失败

- **WHEN** 排序同步失败
- **THEN** 恢复原顺序并提示
