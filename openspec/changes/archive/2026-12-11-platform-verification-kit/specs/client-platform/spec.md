# Spec Delta

## ADDED Requirements

### Requirement: 目标平台验收工具

项目 SHALL 提供 Windows/Linux 实机验收脚本与清单。

#### Scenario: 自动化检查

- **WHEN** 在目标平台运行冒烟脚本
- **THEN** 检查产物、媒体工具、配置目录与后端健康

#### Scenario: 缺失依赖

- **WHEN** ffmpeg/ffplay 缺失
- **THEN** 输出告警但不阻断环境检查

#### Scenario: 人工验收

- **WHEN** 按清单执行
- **THEN** 覆盖音视频、通知与更新等无法自动判定的项目

#### Scenario: 结果记录

- **WHEN** 验收完成
- **THEN** 记录平台、产物哈希、失败项与日志
