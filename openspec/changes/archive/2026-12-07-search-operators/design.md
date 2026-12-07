# Design

## 服务端

`QuerySpec` 新增 channel/mentions/pinned/during：

- `in:#name`：频道名包含匹配（不区分大小写）；
- `mentions:handle`：正文包含 `@handle`；`me` 使用用户名或显示名；
- `pinned:true/false`：按置顶状态过滤；
- `during:YYYY-MM-DD`：按创建日期过滤。

过滤顺序：作者/时间/属性/提及/置顶 → 频道名 → 截断。

## 客户端

本地离线搜索支持 in/mentions/pinned；`during` 依赖服务端完整时间戳，客户端只提示语法。

## 取舍

- 不做 OR 分组；
- 不支持正则；
- 操作符值不能包含空格。
