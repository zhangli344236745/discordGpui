# Design

## SLA CSV

表头 `type,component,date,checks,uptime_percent,incidents,status`，组件与每日各一行。

## 周报

Markdown 包含窗口、生成时间、组件可用率与降级次数、有采样的每日可用率。

## 运营 CSV

`section,name,metric,value`：指标、每日趋势、Top 服务器。

## 取舍

- 不另建后端下载接口；
- 不生成文件，直接复制剪贴板；
- 不做图表导出。
