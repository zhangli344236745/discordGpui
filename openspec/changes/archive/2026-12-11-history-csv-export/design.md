# Design

- `call_history_csv`：表头 friend/kind/type/incoming/outcome/duration_seconds/at。
- `voice_history_csv`：表头 server/channel/joined_at/duration_seconds。
- 字段含逗号/引号/换行时转义。
- 导出当前面板数据；空数据提示。
- 结果提示保存在面板局部字段。
