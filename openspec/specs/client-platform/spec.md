# client-platform Specification

## Purpose

定义客户端在 macOS、Linux、Windows 的构建与发布流水线，保证 tag 推送即可产出可分发产物，并明确实机验收边界。

## Requirements

### Requirement: 跨平台发布流水线

仓库 SHALL 在 tag 推送时自动构建三平台客户端产物。

#### Scenario: tag 构建

- **WHEN** 推送 `v*` tag
- **THEN** 并行构建 macOS、Linux、Windows 产物

#### Scenario: 手动构建

- **WHEN** 手动触发 workflow
- **THEN** 构建并上传 artifacts，不创建 Release

#### Scenario: 发布

- **WHEN** tag 构建全部成功
- **THEN** 创建 GitHub Release 并附带三平台压缩包

#### Scenario: Linux 依赖

- **WHEN** Linux runner 构建 GPUI
- **THEN** 安装 xkbcommon、Wayland、X11、fontconfig、ALSA 等依赖

#### Scenario: 语音开关

- **WHEN** 手动勾选 voice
- **THEN** 使用 `VOICE=1` 构建；默认 `VOICE=0`

#### Scenario: 实机验收

- **WHEN** 流水线产出安装包
- **THEN** 仍需在目标平台完成安装、登录与音视频验收
