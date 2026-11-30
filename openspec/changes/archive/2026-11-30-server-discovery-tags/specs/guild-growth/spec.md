# Spec Delta

## ADDED Requirements

### Requirement: 服务器发现标签与分页

探索接口 MUST 支持按标签过滤、成员数/创建时间排序与 offset/limit 分页；客户端 SHALL 加载真实公开服务器并支持加载更多。

#### Scenario: 标签过滤

- **WHEN** 用户按标签「游戏」筛选
- **THEN** 返回分类为游戏或标签包含游戏的公开服务器

#### Scenario: 排序

- **WHEN** 请求 `sort=new`
- **THEN** 按创建时间从新到旧返回

#### Scenario: 分页

- **WHEN** 请求 `limit=20&offset=20`
- **THEN** 返回下一页数据，客户端追加而不是替换

#### Scenario: 加入服务器

- **WHEN** 用户点击未加入服务器
- **THEN** 调用服务端加入接口，刷新结构并进入欢迎屏幕

#### Scenario: 展示标签

- **WHEN** 服务器配置了标签
- **THEN** 探索卡片显示标签列表

#### Scenario: 离线回退

- **WHEN** 客户端离线
- **THEN** 仍展示种子探索数据并可本地加入演示服务器
