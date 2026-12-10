# Spec Delta

## ADDED Requirements

### Requirement: 成员名单导出

客户端 SHALL 允许导出服务器成员名单。

#### Scenario: 导出

- **WHEN** 管理员点击「导出 CSV」并选择保存位置
- **THEN** 生成当前筛选结果的成员 CSV

#### Scenario: 筛选联动

- **WHEN** 存在搜索或角色筛选
- **THEN** 只导出匹配成员

#### Scenario: 字段

- **WHEN** 生成 CSV
- **THEN** 包含身份名、展示名、昵称、角色、在线、禁言原因与加入分钟

#### Scenario: 转义

- **WHEN** 昵称或禁言原因包含逗号、引号或换行
- **THEN** 按 CSV 规则转义

#### Scenario: 空结果

- **WHEN** 当前筛选没有成员
- **THEN** 提示暂无可导出成员
