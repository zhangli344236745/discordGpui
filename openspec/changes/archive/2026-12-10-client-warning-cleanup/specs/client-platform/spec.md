# Spec Delta

## ADDED Requirements

### Requirement: 客户端干净构建

客户端默认构建 SHALL 不产生编译告警。

#### Scenario: cargo check

- **WHEN** 运行默认 `cargo check`
- **THEN** 不输出 `warning:` 条目

#### Scenario: 功能构建

- **WHEN** 运行 `scripts/build-voice.sh`
- **THEN** 构建成功且不因清理引入错误

#### Scenario: 行为

- **WHEN** 清理未使用代码
- **THEN** 既有功能与测试行为不变

#### Scenario: 特性专用代码

- **WHEN** 函数仅在语音特性或测试中使用
- **THEN** 仅在对应条件外允许 dead_code
