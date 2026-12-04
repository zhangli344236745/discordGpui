# Proposal

## Why

附件上传只校验 MIME，不检测恶意文件。公开社区需要可配置的媒体安全扫描作为上传门禁。

## What Changes

- 新增可配置外部扫描服务：`MEDIA_SCAN_URL`、`MEDIA_SCAN_KEY`、`MEDIA_SCAN_TIMEOUT_SECONDS`、`MEDIA_SCAN_FAIL_CLOSED`。
- 单次上传与分片上传完成前调用扫描；恶意文件返回 400 并拒绝落盘。
- 服务不可用时默认放行（fail-open），可配置 fail-closed 返回 503。
- 未配置扫描服务时行为不变。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-media`：上传媒体安全扫描。

## Impact

- **服务端**：`config.py`、`services/media_scan.py`、`api/v1/uploads.py`、pytest。
- **验证**：pytest、ruff、cargo test、client-e2e、`openspec validate --all --strict`。
