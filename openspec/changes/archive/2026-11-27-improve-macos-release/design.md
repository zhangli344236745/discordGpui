# Design

## Context

`build-voice.sh` 已封装 webrtc 缓存检查、libwebrtc 兼容补丁和 `cargo build --features voice-livekit`。
发布脚本应复用它，而不是重复一套逻辑。

## Goals / Non-Goals

**Goals：** 一条命令产出可分发语音包；可选 DMG/正式签名；体积可见。

**Non-Goals：** Universal2、自动公证（notarize）、Sparkle 自动更新、内置图标设计。

## Decisions

- `VOICE=1` 时调用 `scripts/build-voice.sh --release`，`AUTO_DOWNLOAD` 透传。
- `VOICE=0` 时回退普通 `cargo build --release`。
- `STRIP=1` 默认对 bundle 内二进制执行 `strip -x`（51MB vs 64MB）。
- `SIGN_IDENTITY=-` 使用 ad-hoc；否则 `--options runtime --timestamp`。
- `DMG=1` 使用 `hdiutil ... -format UDZO`，与 zip 体积接近。
- Info.plist 补充 `CFBundleVersion`、分类、本地网络用途说明。
- 体积用 `du -sh` / `ls -lh` 直接打印，避免用户再手动查。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 默认打包变慢/变大 | 语音是产品要求；需要小包用 `VOICE=0` |
| 无 webrtc 缓存时失败 | 提示下载命令，支持 `AUTO_DOWNLOAD=1` |
| strip 影响崩溃符号 | 可用 `STRIP=0` |
| 正式签名需要证书 | 默认 ad-hoc，正式分发传 `SIGN_IDENTITY` |
