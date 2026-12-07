# Spec Delta

## ADDED Requirements

### Requirement: 值班历史归档

值班页面 SHALL 能查看已结束的轮班历史。

#### Scenario: 历史列表

- **WHEN** 请求值班历史
- **THEN** 只返回已结束轮班，按结束时间倒序

#### Scenario: 分页

- **WHEN** 使用 `limit` 与 `offset`
- **THEN** 返回对应页，并在还有数据时给出 `next_offset`

#### Scenario: 排除当前

- **WHEN** 轮班尚未结束
- **THEN** 不出现在历史中

#### Scenario: 客户端加载更多

- **WHEN** 点击「加载更多」
- **THEN** 追加下一页历史且保持倒序

#### Scenario: 空历史

- **WHEN** 没有已结束轮班
- **THEN** 返回空数组且 `has_more=false`
