# Design

## 数据

`permission_templates`：server_id、name、version、template JSON、created_by。

唯一索引（server_id,name,version）。

## 接口

- GET 列表；
- POST 保存当前快照（可传 template 覆盖）；
- POST apply 应用；
- DELETE 删除。

应用复用导入逻辑，记录差异并广播。

## 客户端

权限页输入模板名保存为新版本；列表显示名称 vN、创建者与时间，支持应用/删除。

## 取舍

- 不自动清理旧版本；
- 不做模板重命名；
- 版本号按模板名独立递增。
