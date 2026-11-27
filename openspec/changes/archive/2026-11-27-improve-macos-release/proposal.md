# Proposal

## Why

原 `release-macos.sh` 固定 `cargo build --release`，**不包含 `voice-livekit`**，打出来的包没有真实
音视频；也没有体积优化、DMG 和正式签名入口。

## What Changes

- 默认带 `voice-livekit` 构建，复用 `build-voice.sh` 的 webrtc 缓存/兼容补丁。
- 新增开关：
  - `VOICE=0`：不打包语音（34MB 级别）
  - `STRIP=0`：保留符号
  - `DMG=1`：额外生成压缩 DMG
  - `SIGN_IDENTITY`：默认 ad-hoc，可填 Developer ID 并启用 hardened runtime
- 打包后打印 `.app` / zip / DMG 体积与架构、版本。
- 版本号从 `Cargo.toml` 读取；产物名带架构与 voice 后缀。
- `dist/` 加入 .gitignore。

**BREAKING**：无。默认产物从“无语音”变为“带语音”，但可通过 `VOICE=0` 恢复旧行为。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-client-resilience`：补充 macOS 发布打包的可配置项与体积报告。

## Impact

- **脚本**：`scripts/release-macos.sh`、`scripts/build-voice.sh`（release 完成提示）。
- **文档**：`README.md`、`.gitignore`。
- **验证**：`bash -n`、实际打包 x86_64 语音版并检查体积/签名。
