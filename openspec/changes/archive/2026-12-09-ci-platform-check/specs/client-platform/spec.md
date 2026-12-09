# Spec Delta

## ADDED Requirements

### Requirement: 跨平台编译检查

仓库 SHALL 在 CI 中检查 Linux 与 Windows 客户端编译。

#### Scenario: PR 触发

- **WHEN** 提交 PR 或推送主分支
- **THEN** 运行 macOS 测试与 Linux/Windows `cargo check`

#### Scenario: Linux 依赖

- **WHEN** Linux runner 编译 GPUI
- **THEN** 安装 X11/Wayland/xkbcommon/fontconfig/ALSA/OpenSSL/Vulkan/GL 依赖

#### Scenario: Windows 编译

- **WHEN** Windows runner 编译客户端
- **THEN** 不依赖额外系统包并完成 `cargo check`

#### Scenario: 失败隔离

- **WHEN** 一个平台编译失败
- **THEN** 另一平台仍继续执行并被分别报告

#### Scenario: 实机验收边界

- **WHEN** CI 编译通过
- **THEN** 仍需在目标平台完成安装、登录与音视频验收
