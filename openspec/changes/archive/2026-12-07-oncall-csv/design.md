# Design

## 服务端

- 复用时间窗查询；
- 输出表头 `date,start,end,user,note`；
- 字段含逗号/引号/换行时加引号并转义双引号；
- `Content-Disposition: attachment; filename="oncall.csv"`；
- 不缓存。

## 客户端

从已加载的未来 30 天轮班生成相同 CSV，复制到剪贴板，避免额外网络请求。

## 取舍

- v1 只导出未来窗口，不含历史；
- 不提供 Excel 专用格式。
