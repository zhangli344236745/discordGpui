# Spec Delta

## ADDED Requirements

### Requirement: 语音消息键盘控制

语音卡片 SHALL 支持键盘播放与定位，且 MUST 不与文本输入冲突。

#### Scenario: 空格播放/暂停

- **WHEN** 语音卡片已选中且根元素聚焦，用户按空格
- **THEN** 开始或暂停播放

#### Scenario: 方向键定位

- **WHEN** 用户按左/右方向键
- **THEN** 从当前位置后退/前进 5 秒，并裁剪在 0 到时长之间

#### Scenario: Home/End

- **WHEN** 用户按 Home 或 End
- **THEN** 定位到开头或结尾

#### Scenario: 输入框聚焦

- **WHEN** 输入框正在输入
- **THEN** 空格与方向键保持文本输入行为，不控制语音

#### Scenario: 视觉提示

- **WHEN** 卡片成为键盘目标
- **THEN** 卡片显示强调边框

#### Scenario: 切换会话

- **WHEN** 用户切换频道或私信
- **THEN** 清除键盘目标
