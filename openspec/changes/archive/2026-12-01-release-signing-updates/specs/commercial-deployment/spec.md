# Spec Delta

## ADDED Requirements

### Requirement: macOS 签名公证与更新检查

发布流程 MUST 支持 Developer ID 签名、公证与 staple；发布清单 MUST 提供版本、下载地址与 sha256；客户端 MUST 能检查新版本并打开下载页。

#### Scenario: 正式发布

- **WHEN** 使用 Developer ID + 公证凭据 + DMG=1 执行发布脚本
- **THEN** 生成已签名、已公证、已 staple 的 DMG/ZIP 与 releases.json

#### Scenario: 公证配置缺失

- **WHEN** 未提供公证凭据
- **THEN** 仍可生成签名包，但跳过公证

#### Scenario: 公证前置条件

- **WHEN** 配置公证但未设置 DMG=1 或使用 ad-hoc 签名
- **THEN** 脚本报错退出，避免产出不可公证的包

#### Scenario: 查询最新版本

- **WHEN** 客户端请求 `/releases/latest?platform=macos&arch=arm64`
- **THEN** 返回版本、说明、下载地址、sha256 与大小

#### Scenario: 清单缺失

- **WHEN** 清单文件不存在或平台未配置
- **THEN** 返回 404

#### Scenario: 客户端检查更新

- **WHEN** 用户点击「检查更新」
- **THEN** 显示当前版本与是否有新版本，新版本提供打开下载页按钮

#### Scenario: 已是最新

- **WHEN** 清单版本与当前版本一致
- **THEN** 提示已是最新，不显示下载按钮
