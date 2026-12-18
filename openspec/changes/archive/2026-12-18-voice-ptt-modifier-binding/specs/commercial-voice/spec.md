# Spec Delta

## ADDED Requirements

### Requirement: 按键说话修饰键组合

客户端 SHALL 支持为按键说话录制带 Ctrl/Alt/Shift/Cmd 修饰键的单键组合并精确匹配。

#### Scenario: 录制组合键

- **WHEN** 用户在按键监听状态按下带修饰键的字母或数字键（例如 Ctrl+Shift+V 或 Cmd+Alt+7）
- **THEN** 客户端保存规范顺序的组合绑定，并在设置页显示如 `Ctrl + Shift + V` 的标签

#### Scenario: 精确匹配按下

- **WHEN** 按键说话绑定为组合键
- **THEN** 只有按下主键且修饰键状态与绑定完全一致时才临时开麦；缺少或多余修饰键不触发

#### Scenario: 松开主键

- **WHEN** 组合键按键说话处于激活状态且松开主键（即使修饰键先松开）
- **THEN** 根据主键松开事件进入闭麦或松手延迟流程

#### Scenario: 旧单键与非法偏好兼容

- **WHEN** 偏好中保存旧单键 V/X，或保存非法字符串
- **THEN** 旧单键规范化为无修饰单键（小写），非法值回退为 `v`
