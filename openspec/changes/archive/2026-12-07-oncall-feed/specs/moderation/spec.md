# Spec Delta

## ADDED Requirements

### Requirement: 值班表导出

管理员 SHALL 能导出未来值班表。

#### Scenario: JSON 导出

- **WHEN** 请求未来 30 天导出
- **THEN** 返回服务器信息与轮班数组

#### Scenario: 时间窗

- **WHEN** 指定 `days`
- **THEN** 只包含与该窗口有交集且未结束的轮班

### Requirement: 值班日历订阅

管理员 SHALL 能生成只读 iCal 订阅链接。

#### Scenario: 生成链接

- **WHEN** 管理员生成订阅
- **THEN** 返回一次性的 `.ics` URL，服务端只存哈希

#### Scenario: 订阅访问

- **WHEN** 日历客户端请求有效链接
- **THEN** 返回 VCALENDAR，包含未来 60 天轮班

#### Scenario: 轮换链接

- **WHEN** 再次生成订阅链接
- **THEN** 旧链接立即失效

#### Scenario: 撤销订阅

- **WHEN** 管理员撤销订阅
- **THEN** 当前链接返回 404

#### Scenario: 无效令牌

- **WHEN** 请求不存在的订阅令牌
- **THEN** 返回 404
