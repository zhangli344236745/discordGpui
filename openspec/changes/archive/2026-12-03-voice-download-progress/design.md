# Design

## 状态

`VoiceDownloadState { sent, total, cancel }`，三个原子由 UI 与下载线程共享。

## 下载

- 每 64KB 读取一次，累加 `sent`。
- 响应头存在 Content-Length 时写入 `total`。
- 每 200ms ticker 更新提示文案。
- 新下载先置旧任务 cancel 并替换状态。

## 取消

- 提示条在下载中显示「取消」，置位 cancel。
- 读取循环每个分块检查 cancel，命中后返回。
- UI 显示「已取消语音下载」。

## 完成

- 下载完成先清空状态，再弹保存对话框。
- 保存/失败/取消均复用现有提示条。
