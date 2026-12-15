//! 基础国际化：语言枚举、设置项标签与登录页文案。

use std::sync::atomic::{AtomicU8, Ordering};

use crate::app::SettingsSection;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Language {
    Zh,
    En,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::Zh, Language::En];

    pub fn key(self) -> &'static str {
        match self {
            Language::Zh => "zh-CN",
            Language::En => "en-US",
        }
    }

    pub fn from_key(value: &str) -> Self {
        match value {
            "en-US" | "en" => Language::En,
            _ => Language::Zh,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Language::Zh => "简体中文（中国大陆）",
            Language::En => "English (US)",
        }
    }
}

fn zh(key: &str) -> &'static str {
    match key {
        "login.checking" => "正在连接",
        "login.checking.sub" => "检查后端是否可达…",
        "login.booting" => "正在同步",
        "login.booting.sub" => "拉取账号、服务器与私信数据",
        "login.forgot" => "找回密码",
        "login.forgot.sub" => "输入邮箱获取重置码，再设置新密码",
        "login.register" => "创建账号",
        "login.register.sub" => "只需要邮箱、密码和用户名",
        "login.welcome" => "欢迎回来",
        "login.welcome.sub" => "登录后开始聊天",
        "login.email" => "邮箱",
        "login.password" => "密码",
        "login.username" => "用户名",
        "login.reset_code" => "重置码",
        "login.new_password" => "新密码",
        "login.remember" => "记住我（保存 refresh token）",
        "login.submit" => "登录",
        "login.register_submit" => "注册并进入",
        "login.send_reset" => "发送重置码",
        "login.reset_submit" => "重置密码",
        "login.back" => "返回登录",
        "login.forgot_link" => "忘记密码？",
        "login.have_account" => "已有账号？",
        "login.no_account" => "还没有账号？",
        "login.go_login" => "去登录",
        "login.register_link" => "注册",
        "login.demo" => "使用演示账号：demo@example.com / password123",
        "login.retry" => "重试首屏同步",
        "settings.account" => "账户",
        "settings.privacy" => "隐私与安全",
        "settings.appearance" => "外观",
        "settings.server_folders" => "服务器文件夹",
        "settings.voice" => "声音与视频",
        "settings.notifications" => "通知",
        "settings.text" => "文字与图片",
        "settings.keybinds" => "快捷键",
        "settings.language" => "语言",
        "settings.data" => "数据与存储",
        "settings.support" => "支持与状态",
        "settings.developer" => "开发者",
        "settings.app_review" => "应用审核",
        "settings.server_review" => "服务器审核",
        "settings.ops_dashboard" => "运营看板",
        _ => "",
    }
}

fn en(key: &str) -> &'static str {
    match key {
        "login.checking" => "Connecting",
        "login.checking.sub" => "Checking whether the server is reachable…",
        "login.booting" => "Syncing",
        "login.booting.sub" => "Loading account, servers and direct messages",
        "login.forgot" => "Reset password",
        "login.forgot.sub" => "Request a reset code by email, then choose a new password",
        "login.register" => "Create account",
        "login.register.sub" => "Email, password and username are enough",
        "login.welcome" => "Welcome back",
        "login.welcome.sub" => "Sign in to start chatting",
        "login.email" => "Email",
        "login.password" => "Password",
        "login.username" => "Username",
        "login.reset_code" => "Reset code",
        "login.new_password" => "New password",
        "login.remember" => "Remember me (store refresh token)",
        "login.submit" => "Sign in",
        "login.register_submit" => "Create and continue",
        "login.send_reset" => "Send reset code",
        "login.reset_submit" => "Reset password",
        "login.back" => "Back to sign in",
        "login.forgot_link" => "Forgot password?",
        "login.have_account" => "Already have an account?",
        "login.no_account" => "New here?",
        "login.go_login" => "Sign in",
        "login.register_link" => "Create account",
        "login.demo" => "Demo account: demo@example.com / password123",
        "login.retry" => "Retry first sync",
        "settings.account" => "Account",
        "settings.privacy" => "Privacy & Safety",
        "settings.appearance" => "Appearance",
        "settings.server_folders" => "Server folders",
        "settings.voice" => "Voice & Video",
        "settings.notifications" => "Notifications",
        "settings.text" => "Text & Images",
        "settings.keybinds" => "Keybinds",
        "settings.language" => "Language",
        "settings.data" => "Data & Storage",
        "settings.support" => "Support & Status",
        "settings.developer" => "Developer",
        "settings.app_review" => "App Review",
        "settings.server_review" => "Server Review",
        "settings.ops_dashboard" => "Ops Dashboard",
        _ => "",
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

/// 把当前语言设为全局值，供不携带 `DiscordApp` 的 UI 辅助函数读取。
pub fn set_current(language: Language) {
    let value = match language {
        Language::Zh => 0,
        Language::En => 1,
    };
    CURRENT.store(value, Ordering::Relaxed);
}

pub fn current() -> Language {
    match CURRENT.load(Ordering::Relaxed) {
        1 => Language::En,
        _ => Language::Zh,
    }
}

pub fn is_en() -> bool {
    current() == Language::En
}

/// 以中文原文为 key 的核心界面翻译。
///
/// 未收录的字符串原样返回中文，便于分批补齐；动态模板用 `en()` 分支处理。
fn en_ui(zh: &'static str) -> Option<&'static str> {
    Some(match zh {
        "在线" => "Online",
        "离线" => "Offline",
        "加入通话" => "Join call",
        "结束" => "End",
        "视频通话" => "Video call",
        "语音通话" => "Voice call",
        "待发送" => "Pending",
        "上传语音" => "Uploading voice",
        "停止" => "Stop",
        "删除" => "Delete",
        "发送" => "Send",
        "取消" => "Cancel",
        "取消中…" => "Cancelling…",
        "礼物" => "Gift",
        "匹配" => "Matches",
        "选择一个成员" => "Choose a member",
        "全屏" => "Fullscreen",
        "区域" => "Region",
        "取消静音" => "Unmute",
        "屏幕" => "Screen",
        "已静音" => "Muted",
        "摄像头" => "Camera",
        "断开" => "Disconnect",
        "暂无音效，可在服务器设置 → 音板上传" => {
            "No sounds yet. Upload one in Server Settings → Soundboard."
        }
        "本地静音" => "Muted locally",
        "还原" => "Restore",
        "静音" => "Mute",
        "音板" => "Soundboard",
        "你" => "You",
        "语音已连接 · 点此查看房间" => "Voice connected · open the room",
        "通话记录" => "Call history",
        "还没有通话记录。" => "No call history yet.",
        "清空" => "Clear",
        "关闭" => "Close",
        "群组" => "Group",
        "视频" => "Video",
        "语音" => "Voice",
        "参与者" => "Participants",
        "回拨" => "Call back",
        "已拒绝" => "Declined",
        "未接听" => "Missed",
        "已结束" => "Ended",
        "‹ 上一页" => "‹ Previous",
        "下一页 ›" => "Next ›",
        "共享" => "Share",
        "共享中" => "Sharing",
        "待响应" => "Pending",
        "恢复" => "Resume",
        "暂停" => "Pause",
        "点击还原" => "Click to restore",
        "离开" => "Leave",
        "移出" => "Remove",
        "聚焦" => "Focus",
        "记录" => "History",
        "邀请" => "Invite",
        "麦克风" => "Mic",
        "屏幕共享" => "Screen share",
        "刚刚" => "just now",
        "秒" => "s",
        "分" => "m",
        "小时" => "h",
        "天" => "d",
        "语音使用" => "Voice usage",
        "总时长" => "Total time",
        "会话" => "Sessions",
        "独立用户" => "Unique users",
        "平均时长" => "Avg duration",
        "峰值并发" => "Peak concurrent",
        "Top 用户" => "Top users",
        "筛选" => "Filter",
        "重命名分组" => "Rename group",
        "上移" => "Move up",
        "下移" => "Move down",
        "删除分组" => "Delete group",
        "移动到分组" => "Move to group",
        "未分组" => "Ungrouped",
        "新建分组…" => "New group…",
        "已在最前" => "Already first",
        "已在最后" => "Already last",
        "成员回到未分组" => "Members return to Ungrouped",
        "内置命令" => "Built-in commands",
        "服务器命令" => "Server commands",
        "暂无公告" => "No announcement yet",
        "未转写" => "Not transcribed",
        "已转写" => "Transcribed",
        "先输入要定时的消息内容" => "Enter the message to schedule first",
        "不限" => "Unlimited",
        "提前 15 分钟" => "15 min before",
        "提前 1 小时" => "1 hour before",
        "不提醒" => "No reminder",
        "签到" => "Check in",
        "已签到" => "Checked in",
        "订阅日历" => "Subscribe calendar",
        "撤销订阅" => "Revoke subscription",
        "订阅已开启" => "Subscription active",
        "新成员加入通知" => "New member notifications",
        "入群欢迎消息" => "Welcome message",
        "入群自动角色" => "Auto roles on join",
        "入群预览" => "Join preview",
        "自我角色" => "Self roles",
        "上传图标" => "Upload icon",
        "服务器横幅" => "Server banner",
        "上传横幅" => "Upload banner",
        "未设置横幅" => "No banner set",
        "移除横幅" => "Remove banner",
        "移除图标" => "Remove icon",
        "复制 ID" => "Copy ID",
        "搜索审计日志" => "Search audit log",
        "标签" => "Tags",
        "服务器文件夹" => "Server folders",
        "还没有文件夹；到用户设置「服务器文件夹」里新建。" => "No folders yet; create one in User Settings → Server folders.",
        "新建服务器文件夹" => "New server folder",
        "重命名服务器文件夹" => "Rename server folder",
        "文件夹把服务器收进同一组；未加入文件夹的服务器仍单独显示。" => "Folders group servers together; servers outside a folder stay on their own.",
        "重命名只影响显示名称，不会移动文件夹里的服务器。" => "Renaming only changes the display name; servers stay in the folder.",
        "把服务器收进文件夹，服务器栏会按文件夹分组折叠展示。" => "Group servers into folders; the server rail shows them collapsed by folder.",
        "新建文件夹" => "New folder",
        "还没有文件夹。新建后可以把服务器拖进同一个分组。" => "No folders yet. Create one to group servers together.",
        "重命名" => "Rename",
        "成员（按顺序）" => "Members (in order)",
        "好友备注" => "Friend note",
        "备注" => "Note",
        "添加备注" => "Add note",
        "编辑备注" => "Edit note",
        "仅自己可见" => "Only you can see this",
        "备注仅你可见；留空保存即清除。" => "Only you can see this note; save an empty note to clear it.",
        "备注最多 256 个字符" => "Note can be at most 256 characters",
        "还没有成员；用下方服务器芯片加入。" => "No members yet; use the server chips below to add one.",
        "展开" => "Expand",
        "折叠" => "Collapse",
        "已折叠" => "Collapsed",
        "已展开" => "Expanded",
        "点击下面的服务器名把服务器加入文件夹。" => "Click a server below to add it to this folder.",
        "一个服务器只能属于一个文件夹；未加入文件夹的服务器继续单独显示。" => "A server can belong to one folder only; ungrouped servers stay on their own.",
        "文件夹名称不能为空" => "Folder name cannot be empty",
        "文件夹名称已存在" => "Folder name already exists",
        "文件夹颜色" => "Folder color",
        "审核备注" => "Moderation notes",
        "退出登录" => "Log out",
        "立即保存" => "Save now",
        "照常发送并提示" => "Send with notice",
        "清除浏览位置" => "Clear browse position",
        "拦截消息" => "Block message",
        "恢复示例数据" => "Restore sample data",
        "导出我的数据" => "Export my data",
        "导出偏好" => "Export preferences",
        "导入偏好" => "Import preferences",
        "命中关键词时阻止发送" => "Block when keywords match",
        "发出警告" => "Send warning",
        "保存改动" => "Save changes",
        "邮箱" => "Email",
        "至少 20 字，说明应用做什么、需要哪些权限" => "At least 20 characters describing what the app does and which permissions it needs",
        "自定义状态" => "Custom status",
        "用户名" => "Username",
        "用于登录与通知，不会公开展示" => "Used for sign-in and notifications; never shown publicly",
        "显示在消息、用户栏与资料卡上；留空会保存失败" => "Shown on messages, the user bar, and profiles; empty will fail to save",
        "显示在好友列表、成员列表与资料卡上；留空即清除" => "Shown in friends, members, and profiles; clear to remove",
        "显示名称" => "Display name",
        "描述" => "Description",
        "拒绝时必填，会随通知发送给服务器所有者" => "Required when rejecting; sent to the server owner with the notification",
        "拒绝时必填，会随通知发送给开发者" => "Required when rejecting; sent to the developer with the notification",
        "展示在应用目录中的名称" => "Name shown in the app directory",
        "审核意见" => "Review note",
        "官网 / 文档" => "Website / docs",
        "复现步骤、发生时间、期望结果与相关截图说明" => "Steps to reproduce, when it happened, expected result, and screenshots",
        "名称" => "Name",
        "可选，必须为 http/https" => "Optional, must be http/https",
        "关于我" => "About me",
        "全局唯一，好友可以通过用户名找到你" => "Global and unique; friends can find you by username",
        "一句话说明问题，例如「语音通话无法加入」" => "Briefly describe the issue, e.g. \"Voice call won't connect\"",
        "一句话介绍，显示在资料卡上" => "One-line intro shown on your profile",
        "频道权限" => "Channel permissions",
        "邀请好友" => "Invite friends",
        "解除禁言" => "Remove timeout",
        "编辑频道主题" => "Edit channel topic",
        "离开服务器" => "Leave server",
        "禁言 10 分钟" => "Timeout 10 minutes",
        "禁言 1 小时" => "Timeout 1 hour",
        "禁言 1 天" => "Timeout 1 day",
        "欢迎屏幕" => "Welcome screen",
        "标记服务器已读" => "Mark server read",
        "查看频道权限" => "View channel permissions",
        "查看资料卡" => "View profile",
        "新建分类" => "New category",
        "屏蔽成员" => "Block member",
        "复制用户名" => "Copy username",
        "在输入框提及" => "Mention in chat",
        "发送私信" => "Send DM",
        "删除频道" => "Delete channel",
        "创建频道" => "Create channel",
        "搜索审核备注" => "Search moderation notes",
        "作者" => "Author",
        "全部作者" => "All authors",
        "时间" => "Time",
        "全部时间" => "All time",
        "最近 24 小时" => "Last 24 hours",
        "最近 7 天" => "Last 7 days",
        "最近 30 天" => "Last 30 days",
        "复制 CSV" => "Copy CSV",
        "没有匹配的备注" => "No matching notes",
        "没有可复制的备注" => "No notes to copy",
        "仅具备审核权限的成员可见" => "Visible to members with moderation permissions",
        "正在加载审核备注…" => "Loading moderation notes…",
        "暂无审核备注" => "No moderation notes yet",
        "备注不能为空" => "Note cannot be empty",
        "备注最多 500 个字符" => "Note can be at most 500 characters",
        "无法定位成员 ID" => "Could not resolve member ID",
        "30 分钟" => "30 minutes",
        "1 小时" => "1 hour",
        "4 小时" => "4 hours",
        "永不" => "Never",
        "不选择则保留当前过期时间；选择「永不」取消自动清除。" => "Leave unselected to keep the current expiry; choose Never to disable auto-clear.",
        "当前状态已设置自动清除" => "The current status will clear automatically",
        "应用自定义" => "Apply custom",
        "清除状态" => "Clear status",
        "已选择自定义清除时长" => "Custom clear time selected",
        "请输入 1–10080 之间的分钟数" => "Enter a number of minutes from 1 to 10080",
        "重置翻译偏好" => "Reset translation preferences",
        "翻译时隐藏原文" => "Hide original when translated",
        "开启后已翻译消息只显示译文，原文仍可通过关闭开关查看。" => "Translated messages show only the translation; turn this off to see the original.",
        "收藏" => "Favorites",
        "收藏频道" => "Favorite channel",
        "取消收藏频道" => "Unfavorite channel",
        "收藏频道同步失败" => "Failed to sync favorites",
        "打开" => "Open",
        "搜索设置" => "Search settings",
        "最近访问" => "Recently visited",
        "没有匹配的设置" => "No matching settings",
        "今天" => "Today",
        "搜索通话记录" => "Search call history",
        "全部频道" => "All channels",
        "搜索语音记录" => "Search voice history",
        "当前频道" => "Current channel",
        "清理 30 天前" => "Prune older than 30d",
        "24 小时" => "24 hours",
        "7 天" => "7 days",
        "30 天" => "30 days",
        "可自我分配角色" => "Self-assignable roles",
        "欢迎频道" => "Welcome channel",
        "通知所有者" => "Notify owner",
        "未配置" => "Not configured",
        "成员增长" => "Member growth",
        "默认排序" => "Default order",
        "新成员（7 天）" => "New (7d)",
        "老成员（30 天）" => "Long-term (30d)",
        "最近加入" => "Recently joined",
        "净增" => "Net",
        "发现页" => "Discover",
        "其它" => "Other",
        "未读" => "Unread",
        "提及" => "Mentions",
        "私信" => "Direct messages",
        "好友请求" => "Friend requests",
        "系统" => "System",
        "提醒" => "Reminders",
        "活动" => "Events",
        "正在加载成员增长…" => "Loading member growth…",
        "暂无成员变动记录。" => "No member changes yet.",
        "欢迎语模板，支持 {user} 与 {server}" => "Welcome template, supports {user} and {server}",
        "即将开始" => "Upcoming",
        "我报名的" => "Going",
        "我签到的" => "Checked in",
        "搜索活动…" => "Search events…",
        "没有匹配的活动" => "No matching events",
        "可配置" => "Configurable",
        "新建规则并添加关键词后即可生效；变更写入审核日志。" => "New rules take effect once keywords are added; changes are written to the audit log.",
        "未设置；新举报将只通知有处理权限的成员" => "Not set; new reports only notify members who can handle them",
        "尚未发消息" => "No messages yet",
        "尚未投递" => "Not delivered yet",
        "暂无调用" => "No calls yet",
        "服务器权限" => "Server permissions",
        "未知频道" => "Unknown channel",
        "无备注" => "No note",
        "最近会话" => "Recent sessions",
        "暂无语音会话。" => "No voice sessions yet.",
        "正在加载会话…" => "Loading sessions…",
        "已显示全部会话。" => "All sessions loaded.",
        "导出明细 CSV" => "Export details CSV",
        "正在导出会话明细…" => "Exporting session details…",
        "没有可导出的会话。" => "No sessions to export.",
        "暂无语音用户排行。" => "No voice user ranking yet.",
        "暂无语音使用记录。" => "No voice usage yet.",
        "正在加载语音统计…" => "Loading voice analytics…",
        "Enter 创建" => "Enter to create",
        "Enter 发送首个结果" => "Enter to send first result",
        "Enter 跳转" => "Enter to jump",
        "Esc 关闭" => "Esc to close",
        "F / Esc 退出" => "F / Esc to exit",
        "Tab/点击补全，回车执行" => "Tab/click to complete, Enter to run",
        "↑ ↓ 选择" => "↑ ↓ to select",
        "↵ 跳转" => "↵ to jump",
        "上传文件" => "Upload file",
        "上麦申请" => "Request to speak",
        "仅展示历史版本，不提供回滚" => "Historical versions only; rollback disabled",
        "仅文本消息会按计划发送" => "Only text messages are sent on schedule",
        "从剪贴板导入" => "Import from clipboard",
        "从模板开始（可选）" => "Start from a template (optional)",
        "会同时匹配消息正文与发送者昵称" => "Matches message text and sender name",
        "保存兜底值班" => "Save fallback on-call",
        "保存到本地" => "Save locally",
        "保存图标" => "Save icon",
        "保存在本机账号快照中，最多 30 条" => "Saved in local account snapshot, up to 30",
        "保存定时" => "Save schedule",
        "保存当前为新版本" => "Save as new version",
        "保存提及规则" => "Save mention rules",
        "保存每日" => "Save daily",
        "保存链接规则" => "Save link rules",
        "保存频率规则" => "Save frequency rules",
        "允许发言" => "Allow to speak",
        "允许多选" => "Allow multiple",
        "先看看这些频道" => "Preview these channels",
        "全部加入" => "Join all",
        "全部移除" => "Remove all",
        "共享屏幕" => "Share screen",
        "关闭试读" => "Close preview",
        "再点一次取消选择" => "Click again to deselect",
        "切换摄像头" => "Switch camera",
        "切换画质" => "Switch quality",
        "创建投票" => "Create poll",
        "创建服务器" => "Create server",
        "创建活动" => "Create event",
        "创建规则" => "Create rule",
        "删除规则" => "Delete rule",
        "删除角色" => "Delete role",
        "到点后会出现在通知中心" => "Appears in notifications when due",
        "加成者" => "Boosters",
        "加载中" => "Loading",
        "发消息" => "Send message",
        "发言者" => "Speakers",
        "发起投票" => "Start poll",
        "发送好友请求" => "Send friend request",
        "取消屏蔽" => "Unblock",
        "可以多选，之后随时能在侧栏切换。" => "Multiple selections allowed; switch in the sidebar anytime.",
        "图标颜色" => "Icon color",
        "在消息右键菜单里选择「保存消息」即可收藏" => "Use \"Save message\" in the context menu to bookmark",
        "在该分类中创建频道" => "Create a channel in this category",
        "复制链接" => "Copy link",
        "好友" => "Friends",
        "定时" => "Scheduled",
        "定时消息" => "Scheduled messages",
        "对比当前" => "Compare with current",
        "导出 JSON" => "Export JSON",
        "导出到剪贴板" => "Export to clipboard",
        "导出差异 CSV" => "Export diff CSV",
        "封禁列表" => "Ban list",
        "屏幕分享中，等待对方画面…" => "Sharing screen; waiting for the other side…",
        "已创建的邀请" => "Created invites",
        "已应用" => "Applied",
        "已离开语音" => "Left voice",
        "已移除" => "Removed",
        "已读回执" => "Read receipts",
        "应用" => "Apply",
        "应用选区" => "Apply selection",
        "开始 Stage" => "Start Stage",
        "开始聊天" => "Start chatting",
        "当前" => "Current",
        "当前会话还没有置顶消息" => "This conversation has no pinned messages",
        "影响预览" => "Preview impact",
        "待处理提醒" => "Pending reminders",
        "快速模板" => "Quick templates",
        "忽略" => "Ignore",
        "恢复整屏" => "Restore full screen",
        "恢复输入内容" => "Restore input",
        "慢速模式" => "Slow mode",
        "我已阅读并同意以上社区规则" => "I have read and agree to the community rules above",
        "投票问题" => "Poll question",
        "换个关键词、去掉已应用的过滤条件，或把范围切到「全部」" => "Try another keyword, clear filters, or switch scope to All",
        "换个关键词试试" => "Try another keyword",
        "接受" => "Accept",
        "提交审核" => "Submit for review",
        "搜索" => "Search",
        "摄像头已开启，等待对方画面…" => "Camera on; waiting for the other side…",
        "撤回上架" => "Withdraw listing",
        "撤销封禁" => "Revoke ban",
        "斜杠命令" => "Slash commands",
        "新建分组" => "New group",
        "新建活动" => "New event",
        "暂无待发送消息" => "No scheduled messages",
        "暂无角色" => "No roles",
        "最终权限（已叠加频道覆盖）" => "Effective permissions (channel overrides applied)",
        "最近投递" => "Recent deliveries",
        "服务器名称" => "Server name",
        "服务器图标" => "Server icon",
        "服务器所有者" => "Server owner",
        "服务器欢迎屏幕" => "Server welcome screen",
        "服务器表情" => "Server emoji",
        "服务器设置" => "Server settings",
        "服务器通知" => "Server notifications",
        "未同意" => "Not agreed",
        "标记为已读" => "Mark as read",
        "模板 → 当前" => "Template → Current",
        "正在加载图片…" => "Loading image…",
        "每日趋势" => "Daily trend",
        "没有匹配的 GIF，换个关键词试试" => "No matching GIFs; try another keyword",
        "没有匹配的频道或私信" => "No matching channels or DMs",
        "没有找到相关会话" => "No matching conversations",
        "没有被封禁的用户" => "No banned users",
        "法务持有" => "Legal hold",
        "消息提醒" => "Message reminders",
        "消息请求" => "Message requests",
        "添加" => "Add",
        "添加好友" => "Add friend",
        "添加轮班" => "Add shift",
        "清空日志" => "Clear logs",
        "点击即发送" => "Click to send",
        "点击发起新对话" => "Click to start a new conversation",
        "点击目标即可转发，原消息保持不变" => "Click a target to forward; the original stays unchanged",
        "点击预览外的区域或 X 关闭" => "Click outside the preview or X to close",
        "生成并复制链接" => "Generate and copy link",
        "生成订阅链接" => "Generate subscription link",
        "用户名#标签" => "Username#tag",
        "用户设置" => "User settings",
        "离开 Stage" => "Leave Stage",
        "稍后再说" => "Maybe later",
        "等待中" => "Waiting",
        "等待共享画面…" => "Waiting for shared screen…",
        "统计范围" => "Stats range",
        "编辑历史" => "Edit history",
        "草稿" => "Drafts",
        "落地频道" => "Target channel",
        "覆盖只对当前频道生效；静音后未读角标转灰，仍可正常查看消息。" => "Overrides apply to this channel only; muting greys the unread badge but messages remain visible.",
        "规则" => "Rules",
        "角色" => "Roles",
        "角色来源" => "Role source",
        "评分" => "Rating",
        "试试其他名字，或到好友页添加好友" => "Try another name, or add friends from the Friends page",
        "贴纸" => "Stickers",
        "起个名字，或挑一个模板把分类和频道一次铺好。" => "Name it, or pick a template to create categories and channels at once.",
        "跨频道与私信查找历史消息" => "Search history across channels and DMs",
        "跳转" => "Jump",
        "转发消息" => "Forward message",
        "输入关键词开始搜索" => "Type a keyword to search",
        "输入对方的用户名和标签来发送好友请求。" => "Enter their username and tag to send a friend request.",
        "还没有人加成，服务器停在等级 0。" => "No boosters yet; the server stays at level 0.",
        "还没有语音记录；加入语音频道后会自动记录。" => "No voice history yet; it is recorded after joining a voice channel.",
        "还没有选项，在下方输入后回车添加" => "No options yet; type below and press Enter",
        "还没有邀请链接，先在上面生成一条吧" => "No invite links yet; generate one above",
        "这个 Stage 还没有开始活动" => "This Stage has not started yet",
        "这个筛选下没有请求" => "No requests in this filter",
        "这个筛选下还没有活动" => "No events in this filter",
        "这条消息还没有待处理提醒" => "This message has no pending reminders",
        "选择共享区域" => "Select sharing region",
        "选择后可继续输入文字，或直接发送附件" => "After selecting, keep typing or send an attachment",
        "选择本地文件…" => "Choose local file…",
        "选择本地文件上传，或从下面的演示文件中选择" => "Choose a local file, or pick a demo file below",
        "选择要共享的屏幕或应用窗口；共享期间对方可实时看到画面。" => "Choose a screen or app window to share; others see it live.",
        "选项" => "Options",
        "通知设置" => "Notification settings",
        "通过并解封" => "Approve and unban",
        "邀请弹层" => "Invite popover",
        "重命名分类" => "Rename category",
        "重置" => "Reset",
        "频道覆盖" => "Channel overrides",
        "高级过滤：from:作者  has:属性  in:#频道  mentions:成员  pinned:true  after:today  before:today  during:2026-12-01" => "Advanced filters: from:author has:property in:#channel mentions:member pinned:true after:today before:today during:2026-12-01",
        "发布帖子" => "New post",
        "新建帖子" => "New post",
        "已锁定" => "Locked",
        "排序" => "Sort",
        "标签（回车添加，最多 5 个）" => "Tags (Enter to add, up to 5)",
        "标题" => "Title",
        "正文" => "Body",
        "置顶" => "Pin",
        "取消置顶" => "Unpin",
        "解锁" => "Unlock",
        "锁定" => "Lock",
        "该帖子已锁定，无法继续回复" => "This post is locked; no further replies.",
        "返回帖子列表" => "Back to posts",
        "还没有回帖，来抢个沙发" => "No replies yet. Be the first!",
        "没有匹配的帖子" => "No matching posts",
        "点击右上角「新建帖子」发起第一个讨论" => "Click \"New post\" to start the first discussion",
        "试试其他关键词，或切换排序方式" => "Try another keyword or change sorting",
        "还没有帖子" => "No posts yet",
        "（无正文）" => "(no content)",
        "{} 条回帖" => "{n} replies",
        "发布于 {}" => "Posted {}",
        "Enter 发送回复 · Esc 关闭话题" => "Enter to reply · Esc to close thread",
        "话题" => "Thread",
        "还没有回复，来开个头吧" => "No replies yet. Start the conversation.",
        "为你推荐" => "Recommended for you",
        "发现服务器" => "Discover servers",
        "挑一个感兴趣的社区加入，加入后会出现在左侧服务器栏。" => "Find a community to join; it will appear in the server rail.",
        "换个关键词，或切回「全部」分类看看" => "Try another keyword or switch back to All.",
        "探索" => "Discover",
        "暂无公开频道" => "No public channels",
        "暂时没有可试读的消息" => "No preview messages yet",
        "没有找到匹配的服务器" => "No matching servers",
        "预览" => "Preview",
        "频道预览" => "Channel preview",
        "全部" => "All",
        "加入" => "Join",
        "加入服务器" => "Join server",
        "加载中…" => "Loading…",
        "加载更多" => "Load more",
        "学习" => "Learning",
        "已加入" => "Joined",
        "影视" => "Movies",
        "成员预览" => "Member preview",
        "服务器规则" => "Server rules",
        "游戏" => "Gaming",
        "科技" => "Tech",
        "设计" => "Design",
        "音乐" => "Music",
        "人" => "people",
        "名成员" => "members",
        "+ 添加" => "+ Add",
        "保存公告" => "Save announcement",
        "保存名称" => "Save name",
        "成员权限" => "Member permissions",
        "新建" => "New",
        "添加成员" => "Add members",
        "管理员" => "Admin",
        "群主" => "Owner",
        "群组信息" => "Group info",
        "自定义角色" => "Custom roles",
        "创建群组私信" => "Create group DM",
        "创建" => "Create",
        "单选" => "single choice",
        "多选" => "multiple choice",
        "发送中" => "Sending",
        "发送失败" => "Send failed",
        "已发送" => "Sent",
        "已送达" => "Delivered",
        "已读" => "Read",
        "人投票" => "voters",
        "Enter 保存 · Esc 放弃" => "Enter to save · Esc to discard",
        "下一首" => "Next",
        "全选/清空" => "Select all / Clear",
        "回到最新" => "Jump to latest",
        "回复" => "Reply",
        "复制转写" => "Copy transcript",
        "快捷回应" => "Quick reactions",
        "打包导出" => "Export bundle",
        "批量转写" => "Batch transcribe",
        "查看" => "View",
        "标记重要" => "Mark important",
        "结束投票" => "End poll",
        "编辑" => "Edit",
        "群公告" => "Group announcement",
        "（已编辑）" => "(edited)",
        "全部已读" => "Mark all read",
        "收件箱" => "Inbox",
        "标为未读" => "Mark unread",
        "清除" => "Clear",
        "· 切换关键词会自动回到全部分类" => "· Switching keywords returns to All",
        "内容是本地演示文档，与当前已实现的功能保持一致。" => "Content is local demo documentation matching implemented features.",
        "分类" => "Categories",
        "帮助中心" => "Help center",
        "按功能查用法，或直接搜索关键词" => "Search by feature or keyword",
        "换个关键词，或点左侧「全部」看完整列表" => "Try another keyword, or choose All on the left",
        "没有匹配的帮助主题" => "No matching help topics",
        "要点" => "Key points",
        "返回列表" => "Back to list",
        "举报会进入服务器审核队列，请如实填写原因。" => "Reports go to server moderation; please describe the reason accurately.",
        "举报消息" => "Report message",
        "提交举报" => "Submit report",
        "提交申诉" => "Submit appeal",
        "说明误封或情况，管理员会在服务器设置中处理。至少 10 个字符。" => "Explain the false ban or situation; admins handle it in server settings. At least 10 characters.",
        "正在加载，或当前没有其它会话。" => "Loading, or there are no other sessions.",
        "正在加载可用率…" => "Loading uptime…",
        "正在加载分析…" => "Loading analytics…",
        "正在加载运营数据…" => "Loading operations data…",
        "近 7 天" => "Last 7 days",
        "近 30 天" => "Last 30 days",
        "正常" => "Operational",
        "降级" => "Degraded",
        "进行中" => "Ongoing",
        "暂无采样" => "No samples",
        "下架" => "Unpublish",
        "分析" => "Analytics",
        "删除账号" => "Delete account",
        "删除账号不可撤销：消息会被软删，资料匿名化，所有会话立即失效。" => "Deleting an account is irreversible: messages are soft-deleted, the profile is anonymized, and all sessions are revoked.",
        "加入语音前检查画面、设备与权限" => "Check camera, device and permissions before joining voice",
        "回放" => "Playback",
        "复制" => "Copy",
        "复制周报" => "Copy weekly report",
        "导出 CSV" => "Export CSV",
        "已启用：登录时需要 TOTP 验证码" => "Enabled: TOTP code required at sign-in",
        "恢复默认设置" => "Reset settings",
        "拒绝" => "Reject",
        "摄像头预览" => "Camera preview",
        "最近降级" => "Recent incidents",
        "服务器使用" => "Server usage",
        "永久删除" => "Delete permanently",
        "生效日期" => "Effective date",
        "系统音频在部分应用或受版权保护的内容上可能不可用。" => "System audio may be unavailable in some apps or for protected content.",
        "送审" => "Submit for review",
        "通过" => "Approve",
        "需要的权限" => "Required permissions",
        "验证" => "Verify",
        "检查中…" => "Checking…",
        "检查更新" => "Check for updates",
        "所有系统运行正常" => "All systems operational",
        "部分系统降级" => "Partial degradation",
        "正在获取服务状态…" => "Loading service status…",
        "设备列表在加入语音后可用；若系统拒绝麦克风权限，请到 系统设置 → 隐私与安全性 → 麦克风 开启。" => "Device list is available after joining voice. If macOS denies microphone access, enable it in System Settings → Privacy & Security → Microphone.",
        "加入语音后可选择" => "Select after joining voice",
        "加入语音后可切换摄像头与画质；本端预览默认水平镜像。" => "Switch camera and quality after joining voice; your preview is mirrored by default.",
        "当前平台暂不支持摄像头发布，仅 macOS 提供原生采集。" => "Camera publishing is unsupported on this platform; only macOS provides native capture.",
        "加入语音后显示当前生效的处理方式；优先使用系统硬件处理。" => "Shows the active processing mode after joining voice; hardware processing is preferred.",
        "使用系统默认麦克风；测试会自动结束并保存回放。" => "Uses the system default microphone; the test stops automatically and keeps a playback file.",
        "开始测试" => "Start test",
        "未检测到设备" => "No device detected",
        "@提及提醒" => "@mention alerts",
        "主题" => "Theme",
        "互动" => "Interaction",
        "修改密码" => "Change password",
        "偏好设置" => "Preferences",
        "允许 @提及" => "Allow @mentions",
        "免打扰时段" => "Do Not Disturb schedule",
        "共享屏幕时同时发送系统声音；需要 macOS 13 及以上。" => "Share system audio with screen share; requires macOS 13+.",
        "共享系统音频" => "Share system audio",
        "减少消息之间的间距，一屏显示更多内容。" => "Reduce spacing between messages to fit more on screen.",
        "创建 Bot 应用、提交应用目录审核；通过后服务器管理员可以安装。" => "Create bot apps and submit them for directory review; once approved, server admins can install them.",
        "创建应用" => "Create app",
        "双因素认证" => "Two-factor authentication",
        "只有平台管理员可以访问此页面。" => "Only platform admins can access this page.",
        "可用率 / SLA" => "Uptime / SLA",
        "噪音抑制" => "Noise suppression",
        "回声消除" => "Echo cancellation",
        "在 macOS 通知中心显示提及与私信提醒。" => "Show mentions and DM alerts in macOS Notification Center.",
        "在作者名旁显示消息发送时间。" => "Show message time next to the author name.",
        "在新消息到达时显示系统通知。" => "Show a system notification when new messages arrive.",
        "在消息下方显示已有的表情回应。" => "Show existing reactions below messages.",
        "在消息作者旁显示发送时间。" => "Show send time next to the message author.",
        "声音与视频" => "Voice & Video",
        "外观" => "Appearance",
        "头像颜色" => "Avatar color",
        "安全审计" => "Security audit",
        "审核开发者的应用上架申请；通过后立即进入应用目录。" => "Review developer app submissions; approved apps enter the directory immediately.",
        "审核服务器上架发现页的申请；通过后才会出现在公开目录。" => "Review server discovery submissions; approved servers appear in the public directory.",
        "已登录设备" => "Signed-in devices",
        "帧率" => "Frame rate",
        "常用操作的键盘与鼠标入口。macOS 使用 ⌘，Windows / Linux 使用 Ctrl。" => "Keyboard and mouse shortcuts for common actions. Use ⌘ on macOS and Ctrl on Windows/Linux.",
        "应用分析" => "App analytics",
        "应用审核" => "App review",
        "开发者" => "Developer",
        "开启后默认静音，按住 V 时临时开麦；输入框聚焦时不触发。" => "Start muted; hold V to talk temporarily. Ignored while typing.",
        "待审队列" => "Review queue",
        "快捷键" => "Keybinds",
        "我的工单" => "My tickets",
        "我的应用" => "My apps",
        "抑制扬声器外放被麦克风重新采集的回声。" => "Suppress echo from speakers picked up by the microphone.",
        "抑制键盘、风扇与环境噪声。" => "Suppress keyboard, fan and ambient noise.",
        "按键说话（V）" => "Push to talk (V)",
        "控制聊天区中内容与媒体的展示。" => "Control how content and media appear in chat.",
        "控制谁可以与你互动以及你分享的信息。" => "Control who can interact with you and what you share.",
        "提交工单" => "Submit ticket",
        "播放提示音前检查系统音量。" => "Check system volume before playing sounds.",
        "支持与状态" => "Support & Status",
        "收到新私信时显示系统通知。" => "Show a system notification for new DMs.",
        "收到消息或来电时播放提示音。" => "Play a sound for messages and calls.",
        "数据与存储" => "Data & Storage",
        "文字与图片" => "Text & Images",
        "显示时间戳" => "Show timestamps",
        "显示表情回应" => "Show reactions",
        "服务器审核" => "Server review",
        "服务状态" => "Service status",
        "本地快照" => "Local snapshot",
        "查看服务状态、提交问题工单，并跟踪处理进度。" => "Check service status, submit tickets and track progress.",
        "桌面通知" => "Desktop notifications",
        "每日消息" => "Daily messages",
        "浏览位置" => "Browsing location",
        "消息" => "Messages",
        "消息、频道、好友与个人资料保存在本机 JSON 快照里，重启后自动恢复。" => "Messages, channels, friends and profiles are saved in a local JSON snapshot and restored on restart.",
        "消息最多的服务器" => "Top servers by messages",
        "用户、消息、服务器与审核概况；仅统计所选时间窗。" => "Users, messages, servers and moderation overview for the selected window.",
        "画质" => "Quality",
        "界面语言" => "Interface language",
        "私信通知" => "DM notifications",
        "管理你的个人信息与资料展示，改动保存后立刻反映到侧栏用户栏。" => "Manage your profile; saved changes appear in the sidebar immediately.",
        "系统通知" => "System notifications",
        "紧凑消息" => "Compact messages",
        "维护" => "Maintenance",
        "自动增益" => "Auto gain",
        "自动调整麦克风音量，让说话音量保持稳定。" => "Automatically adjust microphone volume to keep your voice steady.",
        "被其他成员提及时特别提醒。" => "Highlight when other members mention you.",
        "被提及时在消息中高亮显示你的名字。" => "Highlight your name in messages when you are mentioned.",
        "设备" => "Devices",
        "语言" => "Language",
        "语音输入" => "Voice input",
        "说明" => "Description",
        "调整主题与消息的显示方式。" => "Adjust theme and how messages are displayed.",
        "账户" => "Account",
        "账户信息" => "Account info",
        "资料预览" => "Profile preview",
        "输入设备" => "Input device",
        "输入音量" => "Input volume",
        "输出设备" => "Output device",
        "输出音量" => "Output volume",
        "运营看板" => "Ops dashboard",
        "选择你希望收到哪些提醒。" => "Choose which alerts you receive.",
        "选择界面显示语言；英文翻译仍在逐步覆盖。" => "Choose the interface language; English coverage is still being expanded.",
        "选择设备并调整输入与输出音量。" => "Choose devices and adjust input/output volume.",
        "通知" => "Notifications",
        "通知音效" => "Notification sounds",
        "键盘" => "Keyboard",
        "隐私与安全" => "Privacy & Safety",
        "隐私与账号" => "Privacy & account",
        "音量" => "Volume",
        "音频处理" => "Audio processing",
        "麦克风测试" => "Microphone test",
        "鼠标与触控" => "Mouse & touch",
        "切换" => "Switch",
        "退出全部设备" => "Sign out all devices",
        "关闭 2FA" => "Disable 2FA",
        "保存" => "Save",
        "开始设置 2FA" => "Set up 2FA",
        "启用" => "Enable",
        "撤销" => "Undo",
        _ => return None,
    })
}

pub fn t(zh: &'static str) -> &'static str {
    if is_en() {
        en_ui(zh).unwrap_or(zh)
    } else {
        zh
    }
}

pub fn tr(language: Language, key: &str) -> &'static str {
    match language {
        Language::Zh => zh(key),
        Language::En => en(key),
    }
}

pub fn settings_section_label(language: Language, section: SettingsSection) -> &'static str {
    let key = match section {
        SettingsSection::Account => "settings.account",
        SettingsSection::Privacy => "settings.privacy",
        SettingsSection::Appearance => "settings.appearance",
        SettingsSection::ServerFolders => "settings.server_folders",
        SettingsSection::VoiceVideo => "settings.voice",
        SettingsSection::Notifications => "settings.notifications",
        SettingsSection::TextImage => "settings.text",
        SettingsSection::Keybinds => "settings.keybinds",
        SettingsSection::Language => "settings.language",
        SettingsSection::Data => "settings.data",
        SettingsSection::Support => "settings.support",
        SettingsSection::Developer => "settings.developer",
        SettingsSection::AppReview => "settings.app_review",
        SettingsSection::ServerReview => "settings.server_review",
        SettingsSection::OpsDashboard => "settings.ops_dashboard",
    };
    tr(language, key)
}

#[cfg(test)]
mod tests {
    use super::{Language, settings_section_label, tr};

    use crate::app::SettingsSection;

    #[test]
    fn language_keys_roundtrip() {
        assert_eq!(Language::from_key("en-US"), Language::En);
        assert_eq!(Language::from_key("zh-CN"), Language::Zh);
        assert_eq!(Language::from_key("unknown"), Language::Zh);
        assert_eq!(Language::En.key(), "en-US");
    }

    #[test]
    fn core_ui_strings_translate_and_fallback() {
        assert_eq!(super::en_ui("全屏"), Some("Fullscreen"));
        assert_eq!(super::en_ui("声音与视频"), Some("Voice & Video"));
        assert_eq!(super::en_ui("麦克风测试"), Some("Microphone test"));
        assert_eq!(super::en_ui("所有系统运行正常"), Some("All systems operational"));
        assert_eq!(super::en_ui("正在加载运营数据…"), Some("Loading operations data…"));
        assert_eq!(super::en_ui("发现服务器"), Some("Discover servers"));
        assert_eq!(super::en_ui("还没有帖子"), Some("No posts yet"));
        assert_eq!(super::en_ui("创建服务器"), Some("Create server"));
        assert_eq!(super::en_ui("服务器设置"), Some("Server settings"));
        assert_eq!(super::en_ui("正在加载图片…"), Some("Loading image…"));
        assert_eq!(super::en_ui("语音使用"), Some("Voice usage"));
        assert_eq!(super::en_ui("峰值并发"), Some("Peak concurrent"));
        assert_eq!(super::en_ui("Top 用户"), Some("Top users"));
        assert_eq!(super::en_ui("内置命令"), Some("Built-in commands"));
        assert_eq!(super::en_ui("未转写"), Some("Not transcribed"));
        assert_eq!(super::en_ui("不限"), Some("Unlimited"));
        assert_eq!(super::en_ui("服务器权限"), Some("Server permissions"));
        assert_eq!(super::en_ui("尚未投递"), Some("Not delivered yet"));
        assert_eq!(super::en_ui("提前 15 分钟"), Some("15 min before"));
        assert_eq!(super::en_ui("签到"), Some("Check in"));
        assert_eq!(super::en_ui("订阅日历"), Some("Subscribe calendar"));
        assert_eq!(super::en_ui("撤销订阅"), Some("Revoke subscription"));
        assert_eq!(super::en_ui("订阅已开启"), Some("Subscription active"));
        assert_eq!(
            super::en_ui("新成员加入通知"),
            Some("New member notifications")
        );
        assert_eq!(super::en_ui("我报名的"), Some("Going"));
        assert_eq!(super::en_ui("搜索活动…"), Some("Search events…"));
        assert_eq!(super::en_ui("入群欢迎消息"), Some("Welcome message"));
        assert_eq!(
            super::en_ui("欢迎语模板，支持 {user} 与 {server}"),
            Some("Welcome template, supports {user} and {server}")
        );
        assert_eq!(super::en_ui("成员增长"), Some("Member growth"));
        assert_eq!(super::en_ui("最近加入"), Some("Recently joined"));
        assert_eq!(super::en_ui("新成员（7 天）"), Some("New (7d)"));
        assert_eq!(super::en_ui("入群自动角色"), Some("Auto roles on join"));
        assert_eq!(super::en_ui("入群预览"), Some("Join preview"));
        assert_eq!(super::en_ui("自我角色"), Some("Self roles"));
        assert_eq!(super::en_ui("复制 ID"), Some("Copy ID"));
        assert_eq!(super::en_ui("上传图标"), Some("Upload icon"));
        assert_eq!(super::en_ui("服务器横幅"), Some("Server banner"));
        assert_eq!(super::en_ui("标签"), Some("Tags"));
        assert_eq!(super::en_ui("服务器文件夹"), Some("Server folders"));
        assert_eq!(super::en_ui("新建文件夹"), Some("New folder"));
        assert_eq!(super::en_ui("折叠"), Some("Collapse"));
        assert_eq!(super::en_ui("创建频道"), Some("Create channel"));
        assert_eq!(super::en_ui("自定义状态"), Some("Custom status"));
        assert_eq!(super::en_ui("保存改动"), Some("Save changes"));
        assert_eq!(super::en_ui("退出登录"), Some("Log out"));
        assert_eq!(super::en_ui("收藏"), Some("Favorites"));
        assert_eq!(super::en_ui("打开"), Some("Open"));
        assert_eq!(super::en_ui("今天"), Some("Today"));
        assert_eq!(super::en_ui("全部频道"), Some("All channels"));
        assert_eq!(
            super::en_ui("搜索语音记录"),
            Some("Search voice history")
        );
        assert_eq!(super::en_ui("搜索设置"), Some("Search settings"));
        assert_eq!(super::en_ui("最近访问"), Some("Recently visited"));
        assert_eq!(
            super::en_ui("搜索通话记录"),
            Some("Search call history")
        );
        assert_eq!(super::en_ui("搜索审计日志"), Some("Search audit log"));
        assert_eq!(
            super::en_ui("清理 30 天前"),
            Some("Prune older than 30d")
        );
        assert_eq!(
            super::en_ui("先输入要定时的消息内容"),
            Some("Enter the message to schedule first")
        );
        assert_eq!(super::en_ui("未收录的字符串"), None);
    }


    #[test]
    fn ui_direct_child_strings_are_translated() {
        fn walk(dir: &std::path::Path, bad: &mut Vec<String>) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, bad);
                } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
                    let Ok(source) = std::fs::read_to_string(&path) else {
                        continue;
                    };
                    for line in source.lines() {
                        let trimmed = line.trim_start();
                        if trimmed.starts_with("//") {
                            continue;
                        }
                        if let Some(rest) = line.split_once(".child(\"").map(|(_, rest)| rest)
                            && rest.chars().next().is_some_and(|ch| ch as u32 >= 0x4e00)
                        {
                            bad.push(format!("{}: {}", path.display(), line.trim()));
                        }
                    }
                }
            }
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ui");
        let mut bad = Vec::new();
        walk(&root, &mut bad);
        assert!(bad.is_empty(), "untranslated direct child strings: {bad:?}");
    }

    #[test]
    fn core_labels_translate() {
        assert_eq!(tr(Language::Zh, "login.submit"), "登录");
        assert_eq!(tr(Language::En, "login.submit"), "Sign in");
        assert_eq!(
            settings_section_label(Language::En, SettingsSection::Language),
            "Language"
        );
        assert_eq!(
            settings_section_label(Language::Zh, SettingsSection::Support),
            "支持与状态"
        );
    }
}
