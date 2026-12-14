# commercial-deployment Specification

## Purpose

定义系统在真实部署环境中的扩展、配置、备份与恢复能力，使服务可以从单机 Demo 升级为可运营的多实例部署。

## Requirements

### Requirement: 数据库后端可切换

系统 SHALL 支持通过配置在 SQLite 与 Postgres 之间切换，且不改业务代码。生产配置 MUST 使用 Postgres；开发默认 SQLite。迁移 MUST 在两种后端都可执行。

#### Scenario: 切换到 Postgres

- **WHEN** 设置 `DATABASE_URL=postgresql+asyncpg://...`
- **THEN** 应用启动、迁移、接口行为与 SQLite 一致

#### Scenario: 开发保持默认

- **WHEN** 未设置数据库配置
- **THEN** 使用本地 SQLite，不要求外部服务

### Requirement: 多实例广播

系统 SHALL 通过 Redis Pub/Sub 或等价机制在多个 worker 间广播 Gateway 事件。单实例部署 MUST 继续可用。

#### Scenario: 双实例收消息

- **WHEN** 实例 A 的用户发消息，实例 B 的订阅者在线
- **THEN** B 在 2 秒内收到 `MESSAGE_CREATE`

#### Scenario: 实例故障

- **WHEN** 其中一个实例停止
- **THEN** 其他实例的实时事件不受影响

### Requirement: 对象存储可切换

附件 SHALL 支持本地磁盘与 S3/MinIO 兼容对象存储两种后端。生产 MUST 使用对象存储；开发默认本地。

#### Scenario: 上传到 MinIO

- **WHEN** 配置 S3 endpoint 并上传附件
- **THEN** 返回可下载 URL，文件存储在对象存储

#### Scenario: 本地开发

- **WHEN** 未配置对象存储
- **THEN** 附件落本地磁盘，接口形状不变

### Requirement: 容器化部署

系统 SHALL 提供一键启动的容器编排，包含 API、数据库、Redis、对象存储与可选 LiveKit。配置 MUST 通过环境变量注入，不含硬编码密钥。

#### Scenario: 一键启动

- **WHEN** 执行 `docker compose up`
- **THEN** 健康检查通过，示例用户可登录并收发消息

#### Scenario: 配置校验

- **WHEN** 缺少必需环境变量
- **THEN** 容器启动失败并输出可读错误

### Requirement: 备份与恢复

系统 SHALL 提供数据库与附件的备份命令与恢复演练脚本。备份 MUST 可在空环境恢复出可用服务。

#### Scenario: 备份恢复

- **WHEN** 执行备份后在新环境恢复
- **THEN** 用户、服务器、消息与附件可访问

#### Scenario: 定时备份

- **WHEN** 启用调度
- **THEN** 备份按策略生成并保留指定天数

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
