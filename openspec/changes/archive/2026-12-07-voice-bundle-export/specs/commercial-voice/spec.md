# Spec Delta

## ADDED Requirements

### Requirement: 语音附件打包导出

语音管理 SHALL 支持批量导出音频与转写。

#### Scenario: 导出全部

- **WHEN** 未选择任何语音点击打包导出
- **THEN** 导出当前会话全部语音

#### Scenario: 导出选中

- **WHEN** 已选择若干语音
- **THEN** 只导出选中项

#### Scenario: 目录与清单

- **WHEN** 选择父目录
- **THEN** 创建 `voice-export-<时间戳>` 目录并写入音频与 `transcripts.md`

#### Scenario: 压缩

- **WHEN** 系统存在 zip 命令
- **THEN** 生成同名 `.zip` 压缩包

#### Scenario: zip 不可用

- **WHEN** zip 执行失败
- **THEN** 保留目录并提示未生成压缩包

#### Scenario: 下载失败

- **WHEN** 某条语音下载失败
- **THEN** 跳过该条，其余继续导出
