# Design

## 交互

- 每个角色行注册 `on_drag(RoleDrag(index))` 与 `on_drop::<RoleDrag>`。
- 拖拽到目标行时调用 `move_role_to(from, to)`：
  1. 从当前列表移除源角色；
  2. 插入到目标下标；
  3. 复用 `move_role_to` 的在线提交、失败回滚和 `refresh_structure`。
- 拖拽幽灵元素透明，不引入额外视觉噪音。
- 方向按钮仍保留，调用 `move_role(index, ±1)`，最终同样走 `move_role_to`。

## 兼容

- 顶部角色固定规则仍由服务端 `PUT /roles/order` 强制执行。
- 离线/演示模式只改本地顺序，不调用接口。

## 取舍

- 不实现拖拽过程中的插入指示线；目标行高亮由现有 hover 提供。
- 不做跨窗口拖拽。
