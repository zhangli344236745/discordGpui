# Spec Delta

## ADDED Requirements

### Requirement: 上传媒体安全扫描

上传完成前 SHALL 调用可配置扫描服务；恶意文件 MUST 被拒绝。

#### Scenario: 恶意文件

- **WHEN** 扫描返回 `clean=false`
- **THEN** 上传返回 400 且不写入存储

#### Scenario: 未配置

- **WHEN** `MEDIA_SCAN_URL` 为空
- **THEN** 跳过扫描，上传保持原行为

#### Scenario: 服务不可用放行

- **WHEN** 扫描超时且 `MEDIA_SCAN_FAIL_CLOSED=false`
- **THEN** 记录日志并允许上传

#### Scenario: 服务不可用拒绝

- **WHEN** 扫描超时且 `MEDIA_SCAN_FAIL_CLOSED=true`
- **THEN** 返回 503

#### Scenario: 分片上传

- **WHEN** 分片上传完成
- **THEN** 同样执行安全扫描
