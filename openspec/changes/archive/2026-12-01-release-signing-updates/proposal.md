# Proposal

## Why

现有 macOS 脚本只做 ad-hoc/Developer ID 签名，没有公证、staple 与更新清单；用户无法确认下载包是否通过 Apple 校验，客户端也没有版本检查入口。

## What Changes

- 发布脚本支持 notarytool 公证与 staple：keychain profile 或 Apple ID 凭据。
- 公证流程要求 `DMG=1`，提交 DMG、staple app 与 DMG，再重新打包 ZIP。
- 自动生成 `releases.json`：版本、说明、发布时间、最低系统、下载地址、sha256、大小。
- 后端新增公开 `GET /releases/latest`，按平台/架构返回发布信息。
- 客户端「支持与状态」新增当前版本、检查更新、下载页入口。
- 文档补充签名/公证/清单部署流程。

**BREAKING**：无。新接口与配置为 additive。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-deployment`：macOS 签名公证与客户端更新检查。

## Impact

- **发布**：`scripts/release-macos.sh`、README、operations。
- **后端**：`config.py`、`system.py`、`releases.example.json`。
- **客户端**：DTO/API、支持与状态页。
- **验证**：pytest、cargo test、build-voice、client-e2e。
