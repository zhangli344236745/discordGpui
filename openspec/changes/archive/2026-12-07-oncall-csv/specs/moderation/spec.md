# Spec Delta

## ADDED Requirements

### Requirement: 值班表 CSV 导出

管理员 SHALL 能导出未来值班表 CSV。

#### Scenario: 导出成功

- **WHEN** 请求 `GET /servers/{id}/oncall/export.csv?days=30`
- **THEN** 返回 `text/csv`，含表头 date/start/end/user/note

#### Scenario: 字段转义

- **WHEN** 备注包含逗号或引号
- **THEN** CSV 字段被正确引号包裹与转义

#### Scenario: 时间窗过滤

- **WHEN** 指定 `days`
- **THEN** 只包含窗口内且未结束的轮班

#### Scenario: 客户端导出

- **WHEN** 管理员点击「导出 CSV」
- **THEN** 当前 30 天轮班以 CSV 复制到剪贴板
