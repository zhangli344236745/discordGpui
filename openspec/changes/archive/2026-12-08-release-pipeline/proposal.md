# Proposal

## Why

macOS/Linux/Windows 发布脚本已存在，但 CI 只做检查与测试；打 tag 不会自动产出三平台安装包，发布仍依赖本机手工执行。

## What Changes

- 新增 `.github/workflows/release.yml`：
  - `v*` tag 或手动触发；
  - 并行构建 macOS / Linux / Windows 产物；
  - 上传构建产物；tag 时自动创建 GitHub Release。
- Linux 构建补齐 GPUI 依赖包。
- 默认关闭 voice-livekit；需要真实音视频的平台可手动勾选 voice 并使用预缓存 libwebrtc。
- 运维文档补充流水线说明。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：跨平台发布流水线。

## Impact

- **仓库**：`.github/workflows/release.yml`、`docs/operations.md`。
- **验证**：YAML 解析、`openspec validate --all --strict`、cargo test；实机安装验收仍需对应平台。
