# 生产部署与运维手册

本手册覆盖 `reach-commercial-baseline`（商用基线）交付的部署、扩展、备份与观测能力。
开发默认仍是单机 SQLite + 本地磁盘 + 内存广播，所有生产增强按环境变量启用。

## 1. 部署形态

### 单机开发（默认）

```bash
cd server
uv run alembic upgrade head
uv run uvicorn app.main:app --port 8080
```

### Docker Compose（Postgres + Redis + API）

```bash
docker compose up -d --build          # API 暴露在 127.0.0.1:8081
./scripts/compose-smoke.sh            # 注册→建服→发消息→附件→下载 全链路
```

### 对象存储（MinIO / S3 兼容）

```bash
docker compose -f docker-compose.yml \
  -f docker-compose.object-storage.yml \
  --profile object-storage up -d
```

- 容器内写 `minio:9000`，预签名下载 URL 用 `S3_PUBLIC_ENDPOINT`（客户端可达地址）。
- 未配置 `S3_*` 时自动回退本地磁盘，接口形状不变。

### 环境变量

见 [.env.production.example](../.env.production.example)。要点：

| 变量 | 作用 |
| --- | --- |
| `DATABASE_URL` | SQLite（默认）或 `postgresql+asyncpg://…` |
| `REDIS_URL` | 为空=内存广播；配置后多实例 Pub/Sub |
| `S3_ENDPOINT` / `S3_PUBLIC_ENDPOINT` | 对象存储内网 / 外网地址 |
| `MAIL_BACKEND` | `log`（默认，写日志+进程 outbox）或 `smtp` |
| `UPLOAD_USER_QUOTA_BYTES` | 单用户附件配额，0=不限 |
| `PUSH_VAPID_PRIVATE_KEY` | WebPush 私钥路径/PEM；为空=只保存端点不投递 |
| `PUSH_VAPID_PUBLIC_KEY` | 浏览器订阅用的 Application Server Key |
| `JWT_SECRET` | 生产必须替换 |

### 推送（WebPush）

```bash
cd server
uv run vapid --gen                          # 生成 private_key.pem / public_key.pem
uv run vapid --applicationServerKey -k private_key.pem   # 得到客户端订阅用的公钥
```

- `PUSH_VAPID_PRIVATE_KEY` 指向私钥文件（或直接粘贴 PEM），`PUSH_VAPID_PUBLIC_KEY` 填上面的
  Application Server Key，`PUSH_VAPID_SUBJECT` 用 `mailto:`。
- 未配置私钥时 `POST /push/subscribe` 仍可保存端点，但返回 `delivery=demo`，不会投递。
- 配置后：通知落库提交后异步发送；端点返回 404/410 会自动从订阅列表删除，其它错误保留重试。
- 当前客户端是 GPUI 桌面应用，未内置 WebPush 订阅；该投递面向浏览器/中继服务。桌面端系统通知
  需要后续接 macOS UNUserNotificationCenter 或 APNs。

## 2. 水平扩展

- 多实例：每个实例 `REDIS_URL` 指向同一 Redis；事件经 Pub/Sub 广播，控制消息（会话撤销踢 Gateway）跨实例生效。
- 验证：`server/scripts/multi-instance-smoke.sh`（实例 A 发消息，实例 B 的订阅者 2 秒内收到）。
- Postgres 迁移与 SQLite 同源；FTS5（SQLite）与 pg_trgm（Postgres）在迁移里按方言分支。

## 3. 备份与恢复

```bash
scripts/backup.sh [输出目录]        # DB + 附件 → backups/discord-backup-<时间>.tar.gz
scripts/restore.sh <包> --yes      # 覆盖式恢复
scripts/backup-smoke.sh            # 建库→备份→清空→恢复→校验 演练
```

定时调度示例（每天 03:00 备份，保留 7 天）：

```cron
0 3 * * * cd /opt/discord && BACKUP_KEEP_DAYS=7 scripts/backup.sh >> backups/backup.log 2>&1
```

### 客户端发布与更新

```bash
SIGN_IDENTITY="Developer ID Application: ..." DMG=1 \
NOTARY_PROFILE="dgpui-notary" \
RELEASE_BASE_URL="https://downloads.example.com/macos" \
scripts/release-macos.sh
```

- 公证需要 Developer ID 签名与 `DMG=1`；支持 keychain profile 或 Apple ID 凭据。
- 脚本生成 `releases.json`；后端通过 `RELEASES_MANIFEST_PATH` 读取并暴露
  `GET /api/v1/releases/latest?platform=macos&arch=arm64`。
- 客户端在「支持与状态」页检查更新；macOS 可下载并自动安装，Linux/Windows 打开下载页。
- Linux：`scripts/release-linux.sh`；Windows：`scripts/release-windows.ps1`。
- 清单平台键：`macos-arm64`、`macos-x86_64`、`linux-x86_64`、`windows-x86_64`。
- Linux/Windows 的 voice-livekit 需在对应平台验证后以 `VOICE=1`/`-Voice 1` 构建。
- `.github/workflows/release.yml`：推送 `v*` tag 或手动触发时，并行构建 macOS/Linux/Windows 产物并上传 Release；
  默认 `VOICE=0`，需要真实音视频的 runner 可手动勾选 voice 并使用预缓存 libwebrtc。

### 本地语音联调

```bash
scripts/dev-voice.sh --client     # LiveKit + 后端 + 客户端
```

- LiveKit 以 `--dev` 启动，密钥与 `server/app/config.py` 默认值一致；
- webhook 地址必须指向后端端口（默认 8080），否则参与者投影不会更新；
- 后端通过 `LIVEKIT_URL=ws://127.0.0.1:7880` 指向本机 LiveKit（生产用 wss）；
- 若宿主机端口被占用，`PORT=8090 scripts/dev-voice.sh` 并给客户端设置对应的 `DISCORD_API_BASE`。

## 4. 观测

- `GET /metrics`：Prometheus 格式。核心序列：`dgpui_http_requests_total`（含状态码）、
  `dgpui_http_request_seconds`（P95 直方图）、`dgpui_gateway_connections`、
  `dgpui_messages_total`、`dgpui_events_published_total`、`dgpui_http_inflight`。
- 错误聚合：未处理异常按指纹写入 `error_events`，保留最近 `ERROR_EVENT_LIMIT` 条；
  配置 `OPS_TOKEN` 后可用 `X-Ops-Token` 访问 `/api/v1/ops/errors`，配置
  `ALERT_WEBHOOK_URL` 后按指纹冷却推送 Slack 兼容 JSON 告警。
- SLA 告警：健康采样发现整体降级/恢复时，向平台管理员发送应用内通知与邮件；
  配置 `SLA_ALERT_WEBHOOK_URL` 后额外 POST JSON（可选 `SLA_ALERT_WEBHOOK_SECRET` 生成 `X-DGPUI-Signature`）。
  可用 `SLA_ALERT_EMAIL_ENABLED=false` 关闭邮件。
- 日志：一行 JSON（`ts/level/logger/msg/request_id/trace_id/span_id`）；请求 ID 从 `X-Request-ID` 透传或自动生成，并写回响应头。
- 追踪：解析/生成 W3C `traceparent`，响应回写；事件登记日志与 LiveKit RoomService 调用都会带上 traceparent，
  可把网关请求 → outbox 事件 → 外部调用串成一条链路。接 OTLP 采集器时在该 header 基础上补充导出即可。
- 告警规则示例：

```yaml
- alert: HighErrorRate
  expr: sum(rate(dgpui_http_requests_total{status=~"5.."}[5m])) / sum(rate(dgpui_http_requests_total[5m])) > 0.02
  for: 10m
- alert: GatewayDropping
  expr: dgpui_gateway_connections < 1
  for: 30m
```

## 5. 容量基线（Apple Silicon / x86 单机，2026-11）

`server/scripts/loadtest.py --users 10 --messages 100`：

| 指标 | 结果 |
| --- | --- |
| 注册（argon2） | p50 ≈ 650ms（密码哈希成本，符合预期） |
| 消息 REST | p50 ≈ 78ms / p95 ≈ 356ms |
| Gateway 扇出 | p95 ≈ 0ms（广播在响应返回前已送达） |
| 吞吐 | ≈ 14.5 msg/s（受默认用户限流 5 条/5 秒约束，属设计上限而非瓶颈） |

提高吞吐：调大 `RATE_LIMIT_MESSAGES` / 多实例 + Postgres 后重跑。

## 6. CI

[.github/workflows/ci.yml](../.github/workflows/ci.yml)：

- **backend**：ruff、pytest、SQLite 迁移 `upgrade head → downgrade base → upgrade head` 全链回滚。
- **specs**：`openspec validate --all --strict`，规格不合格直接失败。
- **client**（macOS）：`cargo check`、`scripts/check-warnings.sh` 零告警门禁、`cargo test`。
- **platform-check**：Ubuntu 22.04 / Windows 编译检查。
- **compose**：Compose 与对象存储 override 配置校验。

本地等价门禁：

```bash
./scripts/ci-local.sh          # 后端 + 迁移 + OpenSpec + 客户端检查/测试
./scripts/ci-local.sh --full   # 追加真实音视频构建与 client-e2e
```

提交前至少跑一次默认门禁；发布或改动音视频时跑 `--full`。

## 7. 链接预览

消息中的 http(s) 链接会异步抓取 OpenGraph 元数据并缓存：

- `LINK_PREVIEW_ENABLED=0` 可完全关闭（不发起任何外部请求）。
- 仅允许 80/443；拒绝私有/回环/链路本地/保留地址；最多 3 次重定向；3 秒超时、512KB 上限。
- 成功缓存 7 天、失败 1 小时；缓存表 `link_previews`。
- 频道需要 `EMBED_LINKS` 或 `ADMINISTRATOR`，私信不校验。
- 预览任务在进程内异步执行，重启会丢失未完成的抓取（消息编辑可重新触发）。

## 8. 附件上传

- 客户端按 256KB 分片上传：`PATCH /uploads/{id}/content?offset=N`，
  完成后 `POST /uploads/{id}/complete`；取消走 `DELETE /uploads/{id}`。
- 分片暂存在 `UPLOAD_DIR/.partial/{id}.part`，完成时才写入最终存储（S3 也只写一次）。
- `attachments.received_bytes` 记录进度；`offset=0` 会截断重传，重试无需额外协商。
- 原整包 `PUT /uploads/{id}/content` 保留，兼容旧客户端。

## 9. 桌面系统通知（macOS）

客户端通过 `osascript display notification` 调用通知中心，无需额外依赖：

- 首次触发时如系统询问，需在「系统设置 → 通知」中允许 `osascript` / 终端所在应用。
- 通知受「设置 → 通知」里的「桌面通知」「系统通知」开关与免打扰时段控制。
- 当前会话不提醒；频道按「全部 / 仅提及 / 静音」过滤。
- 非 macOS 客户端为空实现，不发起任何调用。

### 可点击通知（terminal-notifier）

点击通知跳转依赖 [terminal-notifier](https://github.com/julienXX/terminal-notifier)
（`brew install terminal-notifier`）。安装后：

- 首次发送通知时 macOS 会询问是否允许；允许后通知可点击。
- 点击执行 `~/.config/discord-gpui/notification-jump.sh`，写入 `jump-request` 并激活客户端。
- 未安装时自动回退到 `osascript`，提醒仍可见，但点击不跳转。
- 若拒绝授权，可在「系统设置 → 通知 → terminal-notifier」重新开启。

