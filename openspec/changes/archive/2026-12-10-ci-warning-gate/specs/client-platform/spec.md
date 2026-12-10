# Spec Delta

## ADDED Requirements

### Requirement: CI 零告警门禁

CI SHALL 阻止客户端新增编译告警。

#### Scenario: 普通构建

- **WHEN** cargo check 产生 discord-gpui 告警
- **THEN** 检查脚本返回非零

#### Scenario: 测试目标

- **WHEN** cargo test --no-run 产生告警
- **THEN** 检查脚本返回非零

#### Scenario: 依赖告警

- **WHEN** 依赖 crate 产生告警
- **THEN** 不影响本项目检查结果

#### Scenario: 干净构建

- **WHEN** 没有本项目告警
- **THEN** 脚本输出 `cargo warnings: none` 并返回 0
