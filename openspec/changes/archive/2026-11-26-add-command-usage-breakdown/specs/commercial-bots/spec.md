# Spec Delta

## ADDED Requirements

### Requirement: 斜杠命令按用户与频道细分

系统 SHALL 记录每次成功调用斜杠命令的用户与频道，并在命令列表中返回调用最多的用户/频道摘要。

#### Scenario: 用户细分

- **WHEN** 阿岚调用 `/deploy` 2 次、小明 1 次
- **THEN** 管理页显示「用户：阿岚 2 · 小明 1」

#### Scenario: 频道细分

- **WHEN** `/deploy` 在 #一般 调用 2 次、#dev 1 次
- **THEN** 管理页显示「频道：#一般 2 · #dev 1」

#### Scenario: 内置命令

- **WHEN** 用户执行 `/help` 或 `/shrug`
- **THEN** 明细同样记录并显示，尽管没有自定义命令行

#### Scenario: 前 3 名

- **WHEN** 某命令有超过 3 个用户或频道
- **THEN** 只返回调用次数/最近时间最高的 3 个

#### Scenario: 老数据

- **WHEN** 命令在明细表上线前已有调用
- **THEN** 总次数仍显示，用户/频道明细为空，不报错

#### Scenario: 失败调用

- **WHEN** 命令不存在或执行失败
- **THEN** 不写入明细，也不增加总次数
