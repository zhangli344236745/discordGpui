# Spec Delta

## ADDED Requirements

### Requirement: 可配置的 macOS 发布打包

发布脚本 SHALL 默认生成带真实音视频的 `.app` 与 zip，并允许通过环境变量关闭语音、关闭 strip、生成 DMG 或使用正式签名；打包完成 MUST 报告产物体积。

#### Scenario: 默认打包

- **WHEN** 运行 `scripts/release-macos.sh`
- **THEN** 使用 `voice-livekit` 构建，输出 `.app` 与带架构/voice 后缀的 zip，并打印体积

#### Scenario: 无语音包

- **WHEN** 设置 `VOICE=0`
- **THEN** 使用普通 release 构建，产物明显更小，语音入口按无 feature 逻辑运行

#### Scenario: DMG

- **WHEN** 设置 `DMG=1`
- **THEN** 额外生成压缩 DMG 并报告体积

#### Scenario: 正式签名

- **WHEN** 设置 `SIGN_IDENTITY` 为 Developer ID
- **THEN** 使用 hardened runtime + timestamp 签名；默认使用 ad-hoc

#### Scenario: webrtc 缓存缺失

- **WHEN** 语音构建缺少预编译 libwebrtc 且未设置 `AUTO_DOWNLOAD=1`
- **THEN** 脚本给出缓存路径与下载提示并退出，不产出无语音的“假语音包”
