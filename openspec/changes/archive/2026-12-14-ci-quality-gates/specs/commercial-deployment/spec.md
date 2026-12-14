# Spec Delta

## ADDED Requirements

### Requirement: 质量门禁

项目 SHALL 在 CI 与本地提供一致的质量门禁。

#### Scenario: 后端

- **WHEN** 运行 CI backend 或本地默认门禁
- **THEN** ruff 与 pytest 通过

#### Scenario: 迁移

- **WHEN** 运行迁移检查
- **THEN** upgrade head、downgrade base、upgrade head 全部成功

#### Scenario: 规格

- **WHEN** 存在未通过严格校验的 OpenSpec 变更
- **THEN** CI specs job 失败

#### Scenario: 客户端

- **WHEN** 运行客户端门禁
- **THEN** cargo check、零告警检查与 cargo test 通过

#### Scenario: 全量

- **WHEN** 以 `--full` 运行本地门禁
- **THEN** 额外执行真实音视频构建与 client-e2e
