# Spec Delta

## ADDED Requirements

### Requirement: 搜索中心快捷筛选

客户端搜索中心 SHALL 在查询为空时提供常用高级过滤器的快捷 chips。

#### Scenario: 快捷添加过滤条件

- **WHEN** 用户点击「有图片」或「置顶」等快捷筛选
- **THEN** 对应 token（如 `has:image`、`pinned:true`）追加到搜索框并立即执行搜索

#### Scenario: 避免重复

- **WHEN** 搜索框已包含相同 token 后再次点击该快捷项
- **THEN** 不重复追加 token，仍执行当前搜索

#### Scenario: 多条件组合

- **WHEN** 用户依次点击多个快捷筛选
- **THEN** token 以空格拼接，已应用的过滤条件 chips 正常展示，可逐项移除
