# Spec Delta

## ADDED Requirements

### Requirement: 跨平台发布与更新

发布流程 SHALL 提供 Linux 与 Windows 打包脚本；客户端 MUST 按当前平台/架构请求更新清单，macOS 自动安装，其他平台打开下载页。

#### Scenario: Linux 打包

- **WHEN** 在 Linux 执行 `scripts/release-linux.sh`
- **THEN** 生成含二进制、桌面文件与图标的 tar.gz 和 `linux-<arch>` 清单

#### Scenario: Windows 打包

- **WHEN** 在 Windows 执行 `scripts/release-windows.ps1`
- **THEN** 生成 zip 与 `windows-<arch>` 清单

#### Scenario: 平台更新检查

- **WHEN** 客户端检查更新
- **THEN** macOS 请求 `macos-*`，Windows 请求 `windows-*`，Linux 请求 `linux-*`

#### Scenario: 自动安装限制

- **WHEN** 非 macOS 用户点击更新
- **THEN** 打开下载页而不是替换应用

#### Scenario: 清单示例

- **WHEN** 运维配置 releases.json
- **THEN** 可同时包含 macos/linux/windows 平台条目
