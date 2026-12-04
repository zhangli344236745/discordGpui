# Design

## 契约

POST multipart `file` 到 `MEDIA_SCAN_URL`，可选 Bearer key。响应：

```json
{ "clean": true }
{ "clean": false, "reason": "eicar" }
```

非 2xx、非 JSON、缺 `clean` 视为服务不可用。

## 上传

- 在 MIME 校验后、写入存储前调用。
- 恶意文件返回 400，不生成存储对象。
- 服务不可用：`fail_closed=false` 记录日志放行；true 返回 503。
- 分片与单次上传共用 `_scan_media`。

## 取舍

- 不内置杀毒引擎；由部署方选择 ClamAV 网关或云扫描 API。
- 不做异步扫描后删除；v1 为同步门禁。
