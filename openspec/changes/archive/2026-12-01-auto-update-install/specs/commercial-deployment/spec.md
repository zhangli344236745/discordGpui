# Spec Delta

## ADDED Requirements

### Requirement: 自动安装更新

客户端 SHALL 下载更新包并校验 sha256，在 macOS 上 MUST 支持替换 `.app`；失败 MUST 回滚并提示。

#### Scenario: 下载校验

- **WHEN** 用户点击下载并安装
- **THEN** 流式下载并计算 sha256，与发布清单一致才继续

#### Scenario: 校验失败

- **WHEN** 下载内容 sha256 不匹配
- **THEN** 删除临时文件并提示校验失败，不修改应用

#### Scenario: DMG 安装

- **WHEN** 更新包为 DMG
- **THEN** 挂载、复制 `.app`、卸载，并提示重启

#### Scenario: ZIP 安装

- **WHEN** 更新包为 ZIP
- **THEN** 解压、复制 `.app`，并提示重启

#### Scenario: 复制失败

- **WHEN** 替换 bundle 失败
- **THEN** 恢复备份并提示手动下载

#### Scenario: 非 macOS

- **WHEN** 非 macOS 客户端点击安装
- **THEN** 提示手动下载，不执行替换
