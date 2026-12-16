# Spec Delta

## ADDED Requirements

### Requirement: 加入申请分页加载

客户端 SHALL 分页加载加入申请。

#### Scenario: 首页

- **WHEN** 打开加入申请页
- **THEN** 加载前 20 条并显示总数

#### Scenario: 加载更多

- **WHEN** has_more 为 true 且点击「加载更多」
- **THEN** 追加下一页并按 ID 去重

#### Scenario: 角标总数

- **WHEN** 打开服务器设置
- **THEN** 使用分页接口 total 更新待处理角标

#### Scenario: 全部通过

- **WHEN** 仍有未加载页面
- **THEN** 不显示「全部通过」以免只处理已加载部分
