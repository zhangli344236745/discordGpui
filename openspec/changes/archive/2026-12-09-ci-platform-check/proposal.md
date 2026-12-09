# Proposal

## Why

发布流水线只在 tag/手动触发时构建 Linux/Windows，日常 PR 无法发现跨平台编译错误；GPUI 依赖在不同平台差异大，等到发布才发现问题成本高。

## What Changes

- CI 新增 `platform-check` 矩阵：
  - `ubuntu-22.04`：安装 xkbcommon/Wayland/X11/xcb/fontconfig/ALSA/OpenSSL/Vulkan/GL 等依赖；
  - `windows-latest`：直接编译检查；
  - 两平台执行 `cargo check --quiet`。
- `release.yml` 的 Linux runner 同步补齐 xcb-shape/xfixes、Vulkan 与 GL 依赖。
- 验证 YAML 解析；实机安装与音视频验收仍由目标平台人工完成。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：日常跨平台编译检查。

## Impact

- **仓库**：`.github/workflows/ci.yml`、`.github/workflows/release.yml`。
- **客户端**：无运行时代码改动。
- **验证**：YAML 解析、`cargo test`、`openspec validate --all --strict`；CI 首次运行在 GitHub。
