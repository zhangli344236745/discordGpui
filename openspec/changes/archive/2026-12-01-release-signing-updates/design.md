# Design

## Context

`release-macos.sh` 已支持 Developer ID 与 DMG；后端已有静态配置接口；客户端支持打开系统浏览器。

## Goals / Non-Goals

**Goals：** 可分发的签名/公证包；可部署的版本清单；客户端能检查新版本。

**Non-Goals：** 自动下载替换安装、增量更新、Sparkle 集成、Windows/Linux 打包。

## Decisions

- **公证**：`NOTARY_PROFILE` 优先；否则 `APPLE_ID + APPLE_TEAM_ID + APPLE_APP_PASSWORD`。
- **顺序**：签名 → 生成 DMG → 公证 DMG → staple app/DMG → 重新生成 ZIP。
- **清单**：脚本输出 `releases.json`，平台键为 `macos-${uname -m}`，URL 来自 `RELEASE_BASE_URL`。
- **后端**：读取 `RELEASES_MANIFEST_PATH`，缺文件或平台缺失返回 404；优先精确架构，回退 `macos-universal`。
- **客户端**：按 `std::env::consts::ARCH` 映射 arm64/x86_64；版本不同提示新版本并打开下载页。
- **安全**：下载 URL 仅通过系统浏览器打开；sha256 供发布页/运维校验。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 公证凭据泄露 | 推荐 keychain profile，不写入仓库 |
| 公证失败 | 脚本 `set -e` 中止，不产出清单 |
| 清单与文件不一致 | 脚本用实际产物计算 sha256/大小 |
| 非自动更新 | 明确为检查+下载，后续再接 Sparkle |
