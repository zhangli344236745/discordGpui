# Design

## 分类豁免

- `config.exempt_category_ids`，最多 20 个；
- 创建/更新校验分类属于当前服务器；
- 扫描传入 `channel.category_id`，命中豁免分类时跳过该规则；
- 与角色/频道豁免同时存在时满足任一即跳过。

## 导出

`GET /servers/{id}/automod/export` 返回：

```json
{"version":1, "rules":[{name,enabled,action,trigger,keywords,allow_domains,...,exempt_*}]}
```

不包含本服 id 与创建时间。

## 导入

`POST /servers/{id}/automod/import` 接收最多 50 条：

- 重名规则跳过；
- 合法配置原样保留；
- 角色/频道/分类引用只保留目标服务器存在的 id；
- 逐条广播 `AUTOMOD_RULE_CREATE`；
- 写一条汇总审计。

## 客户端

「导出到剪贴板」写入格式化 JSON；「从剪贴板导入」解析 `rules` 数组或直接数组。

## 取舍

- v1 按 id 引用，跨服导入会丢弃豁免引用；
- 不做版本迁移，`version` 仅作未来扩展；
- 导入不覆盖同名规则。
