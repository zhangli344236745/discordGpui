# Spec Delta

## ADDED Requirements

### Requirement: 客户端通知增量分页

客户端 SHALL 在收件箱按游标继续加载更早的服务端通知，并在没有更多数据时隐藏加载入口；增量结果 MUST 去重且保持时间倒序。

#### Scenario: 加载更早通知

- **WHEN** 用户点击收件箱底部的「加载更早的通知」
- **THEN** 客户端以当前最后一条通知 id 作为 `before` 请求下一页，并把结果追加到列表末尾

#### Scenario: 没有更多

- **WHEN** 服务端返回 `has_more=false`
- **THEN** 「加载更早的通知」按钮消失，不再发起请求

#### Scenario: 去重

- **WHEN** 加载期间列表已被实时事件刷新，返回页包含已有通知
- **THEN** 重复 id 不重复展示，顺序仍为新到旧

#### Scenario: 加载中

- **WHEN** 上一页请求尚未完成
- **THEN** 按钮显示「加载中…」且不重复发起请求
