# Proposal

## Why

服务端已有 `GET /me/data-export` 与 `POST /me/account/delete`，但客户端没有任何入口：
用户无法下载自己的数据，也无法自助删除账号，属于商用合规缺口。

## What Changes

- 设置 → 数据页新增「隐私与账号」：
  - 「导出我的数据」拉取服务端 JSON，弹出保存对话框写入文件；
  - 「删除账号」展开密码确认卡，校验后调用删除接口。
- 删除成功：
  - 清除本地快照文件；
  - 关闭确认卡并退出登录，回到登录页。
- 错误（密码错误/网络失败）在页面内显示提示。
- 删除/导出过程使用现有网络线程，不阻塞 UI。

**BREAKING**：无。新增 UI 与客户端 API 封装，复用已有端点。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-identity`：账号数据导出与自助删除。

## Impact

- **客户端**：`net/api.rs`、`app.rs`、`ui/settings/pages.rs`。
- **后端**：无改动（已有端点与测试）。
- **验证**：`cargo test`、client-e2e、`pytest tests/test_compliance.py`。
