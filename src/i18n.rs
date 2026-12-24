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
        "settings.template_review" => "模板审核",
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
        "settings.template_review" => "Template review",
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
        "清理旧备注失败" => "Failed to prune old notes",
        "清理旧备注需要联网" => "Pruning old notes requires a connection",
        "请输入 1–3650 之间的天数" => "Enter a number of days from 1 to 3650",
        "天数（1–3650）" => "Days (1–3650)",
        "清理" => "Prune",
        "删除早于指定天数的审核备注，不可撤销。" => "Deletes moderation notes older than the given number of days. This cannot be undone.",
        "清理旧审核备注" => "Prune old moderation notes",
        "清理旧备注" => "Prune old notes",
        "需要 KICK_MEMBERS 权限" => "KICK_MEMBERS permission required",
        "导出审核备注失败" => "Failed to export moderation notes",
        "导出审核备注需要联网" => "Exporting moderation notes requires a connection",
        "导出审核备注" => "Export moderation notes",
        "填写模板码时将使用该模板，忽略上方卡片。" => "When a code is provided it is used instead of the cards above.",
        "或用模板码" => "Or use a template code",
        "预览模板" => "Preview template",
        "请输入模板码" => "Enter a template code",
        "预览模板需要联网" => "Template preview requires a connection",
        "模板码无效或已删除" => "Invalid or deleted template code",
        "热门模板" => "Popular templates",
        "最新" => "Newest",
        "热门" => "Popular",
        "暂无使用记录" => "No usage yet",
        "模板目录" => "Template directory",
        "用社区分享的分类与频道结构快速创建服务器。" => "Create a server quickly from a shared category and channel structure.",
        "正在加载模板…" => "Loading templates…",
        "没有找到匹配的模板" => "No matching templates",
        "用模板创建" => "Create from template",
        "查看结构" => "View structure",
        "模板结构" => "Template structure",
        "模板结构加载失败" => "Failed to load template structure",
        "次使用" => "uses",
        "应用到服务器" => "Apply to server",
        "应用模板到服务器" => "Apply template to a server",
        "只补齐缺失的分类与频道，已存在的同名项会跳过。" => "Only missing categories and channels are added; existing names are skipped.",
        "模板已应用" => "Template applied",
        "应用模板失败" => "Failed to apply template",
        "需要目标服务器的管理权限" => "Manage Server permission is required on the target",
        "应用模板需要联网" => "Applying a template requires a connection",
        "举报模板" => "Report template",
        "加入申请加载失败" => "Failed to load join requests",
        "已提交加入申请，等待管理员审批" => "Join request submitted; waiting for approval",
        "处理加入申请失败" => "Failed to resolve join request",
        "已拒绝加入申请" => "Join request rejected",
        "已通过加入申请" => "Join request approved",
        "当前没有待处理的加入申请。" => "No pending join requests.",
        "正在加载加入申请…" => "Loading join requests…",
        "开启后，通过发现页加入需管理员在「加入申请」中审批。" => "When enabled, joining from Discover requires approval under Join requests.",
        "加入需要审批" => "Require approval to join",
        "加入申请" => "Join requests",
        "未回答" => "Not answered",
        "提交申请" => "Submit application",
        "回答入群问题" => "Answer join question",
        "入群问题会显示在加入申请弹层中，申请人填写回答后管理员可见。" => "The join question is shown when applying; admins see the applicant's answer.",
        "入群问题最多 200 个字符" => "Join question can be at most 200 characters",
        "入群问题保存失败，请稍后重试" => "Failed to save question; try again",
        "问题已保存" => "Question saved",
        "保存问题" => "Save question",
        "入群问题" => "Join question",
        "尚未设置入群问题" => "No join questions yet",
        "添加问题" => "Add question",
        "移除" => "Remove",
        "最多设置 3 个入群问题，申请人需逐一回答；回答会显示在加入申请中。" => "Set up to 3 join questions; applicants answer each one and admins see the answers.",
        "请输入入群问题" => "Enter a join question",
        "最多添加 3 个入群问题" => "You can add up to 3 join questions",
        "请回答以下问题" => "Answer the questions below",
        "未设置入群问题" => "No join questions configured",
        "填写你的回答" => "Write your answer",
        "未归档" => "Active",
        "已归档" => "Archived",
        "状态" => "Status",
        "归档" => "Archive",
        "恢复备注" => "Restore note",
        "关闭耳机" => "Deafen",
        "开启耳机" => "Undeafen",
        "服务器 Deafen" => "Server deafened",
        "管理员已对你启用服务器 Deafen" => "An admin server-deafened you",
        "管理员已对你启用服务器 Deafen，无法自行解除" => "An admin server-deafened you; you cannot undeafen yourself",
        "服务器 Deafen 操作失败" => "Server deafen failed",
        "服务器静音" => "Server muted",
        "管理员已对你启用服务器静音" => "An admin server-muted you",
        "管理员已对你启用服务器静音，无法自行解除" => "An admin server-muted you; you cannot unmute yourself",
        "移动到语音频道" => "Move to voice channel",
        "语音频道人数上限" => "Voice channel user limit",
        "设置人数上限" => "Set user limit",
        "保存人数上限失败" => "Failed to save user limit",
        "设置语音频道状态" => "Set voice channel status",
        "保存语音频道状态失败" => "Failed to save voice channel status",
        "音板音量" => "Soundboard volume",
        "音板静音" => "Mute soundboard",
        "仅本机静音音板与远端音效，不影响其他声音。" => "Mute soundboard and remote sound effects on this device only.",
        "输入灵敏度" => "Input sensitivity",
        "灵敏度越高，越轻的声音也会被判定为语音。" => "Higher sensitivity treats softer sounds as voice.",
        "灵敏度门限" => "Sensitivity threshold",
        "检测到语音" => "Voice detected",
        "环境安静" => "Quiet",
        "未检测到语音" => "No voice detected",
        "加入活动频道" => "Join event channel",
        "当前服务器没有可用频道" => "This server has no available channels",
        "无可用频道" => "No channels available",
        "落地频道无效，请重新选择" => "The selected channel is no longer valid; choose another",
        "活动尚未开始或已结束，暂时无法加入频道" => "The event has not started or has ended; channel cannot be joined",
        "活动绑定的频道不存在" => "The event's linked channel does not exist",
        "活动绑定的频道不是语音或 Stage 频道" => "The event's linked channel is not a voice or Stage channel",
        "录音完成，但未检测到语音；可调高输入灵敏度" => "Recording finished, but no voice was detected; try raising input sensitivity",
        "播放音效失败" => "Failed to play soundboard",
        "未连接语音频道" => "Not connected to a voice channel",
        "没有其他语音频道" => "No other voice channels",
        "移动语音成员失败" => "Failed to move voice member",
        "已移动语音成员" => "Voice member moved",
        "无法定位目标语音频道" => "Could not find target voice channel",
        "已归档备注" => "Note archived",
        "已恢复备注" => "Note restored",
        "拒绝理由" => "Reason",
        "没有已拒绝的加入申请。" => "No rejected join requests.",
        "没有已通过的加入申请。" => "No approved join requests.",
        "已通过" => "Approved",
        "待处理" => "Pending",
        "批量处理加入申请失败" => "Failed to resolve join requests in bulk",
        "全部通过" => "Approve all",
        "查看加入申请" => "View join requests",
        "审批通过后自动成为成员；可前往「加入申请」查看全部。" => "Approved applicants become members automatically; open Join requests to see them all.",
        "待处理加入申请" => "Pending join requests",
        "拒绝理由会随通知发送给申请人；24 小时内不能再次申请。" => "The reason is sent to the applicant with the notification; they cannot reapply for 24 hours.",
        "拒绝理由（可选）" => "Reject reason (optional)",
        "拒绝加入申请" => "Reject join request",
        "处理用户对公开服务器模板的举报；下架后模板不再出现在目录与按码创建中。" => "Handle reports against public server templates; taken-down templates disappear from the directory and code creation.",
        "正在加载模板举报…" => "Loading template reports…",
        "当前没有待处理的模板举报。" => "No pending template reports.",
        "已下架" => "Taken down",
        "公开中" => "Public",
        "举报人" => "Reporter",
        "原因" => "Reason",
        "驳回" => "Reject",
        "下架模板" => "Take down",
        "需要平台管理员权限" => "Platform admin permission required",
        "模板举报加载失败" => "Failed to load template reports",
        "已下架模板" => "Template taken down",
        "已驳回举报" => "Report rejected",
        "处理举报失败" => "Failed to resolve report",
        "垃圾信息" => "Spam",
        "侵权内容" => "Infringing content",
        "欺诈" => "Fraud",
        "其他" => "Other",
        "选择原因，平台管理员会审核处理。" => "Choose a reason; platform admins will review it.",
        "举报已提交" => "Report submitted",
        "举报失败" => "Failed to submit report",
        "举报模板需要联网" => "Reporting a template requires a connection",
        "模板" => "Templates",
        "服务器" => "Servers",
        "共同关系" => "Shared connections",
        "共同服务器" => "Mutual servers",
        "共同好友" => "Mutual friends",
        "共同私信" => "Shared DMs",
        "使用模板码创建服务器需要联网" => "Creating from a template code requires a connection",
        "模板码已复制" => "Template code copied",
        "保存模板需要联网" => "Saving templates requires a connection",
        "需要 MANAGE_SERVER 权限" => "MANAGE_SERVER permission required",
        "模板加载失败" => "Failed to load templates",
        "模板删除失败" => "Failed to delete template",
        "模板已删除" => "Template deleted",
        "模板保存失败" => "Failed to save template",
        "模板已保存" => "Template saved",
        "个频道" => "channels",
        "个分类" => "categories",
        "已保存模板" => "Saved templates",
        "复制模板码" => "Copy template code",
        "模板只包含分类与频道，不含成员、消息与角色权限。" => "Templates include categories and channels only, not members, messages, or role permissions.",
        "保存为模板" => "Save as template",
        "模板说明" => "Template description",
        "模板名称" => "Template name",
        "保存当前结构" => "Save current structure",
        "服务器模板" => "Server templates",
        "验证等级" => "Verification level",
        "非成员可在发现页只读该频道最近 10 条消息；关闭后不展示" => "Non-members can read the latest 10 messages in Discover; hidden when disabled",
        "限制新成员发言：验证邮箱、账号时长，降低刷号与骚扰。" => "Restrict new members: verify email and account age to reduce spam and abuse.",
        "链接规则" => "Link rules",
        "邀请频道" => "Invite channel",
        "邀请排行榜" => "Invite leaderboard",
        "邀请增长" => "Invite growth",
        "通过邀请或发现页加入时，向服务器所有者发送通知。" => "Notify the server owner when someone joins via invite or Discover.",
        "选择角色" => "Select role",
        "这些频道内的消息不参与该规则扫描" => "Messages in these channels are excluded from this rule",
        "还没有音效。上传 5 秒以内的 mp3/wav/m4a，成员可在语音房间播放。" => "No sound effects yet. Upload an mp3/wav/m4a under 5 seconds for members to play in voice rooms.",
        "还没有邀请排行数据。" => "No invite leaderboard data yet.",
        "还没有邀请使用记录。" => "No invite usage yet.",
        "还没有节假日。" => "No holidays yet.",
        "还没有自定义表情，上传一张图片后可在消息里用 :name: 引用。" => "No custom emojis yet; upload an image and reference it in messages as :name:.",
        "还没有权限变更记录。" => "No permission changes yet.",
        "还没有机器人。" => "No bots yet.",
        "还没有已结束的轮班。" => "No finished shifts yet.",
        "还没有命令，或正在加载…" => "No commands yet, or still loading…",
        "还没有创建应用。" => "No apps created yet.",
        "还没有关键词，在下方输入添加" => "No keywords yet; add one below",
        "还没有公开应用。开发者可在「用户设置 → 开发者」创建并送审。" => "No public apps yet. Developers can create and submit one in User Settings → Developer.",
        "还没有保存的模板。" => "No saved templates yet.",
        "还没有事件订阅。" => "No event subscriptions yet.",
        "还没有 Webhook。" => "No webhooks yet.",
        "跨服务器权限模板" => "Cross-server permission templates",
        "资料只保存在内存里，重启应用会恢复初始值。" => "Profile is kept in memory only; restarting restores initial values.",
        "豁免频道" => "Exempt channels",
        "豁免角色" => "Exempt roles",
        "豁免分类" => "Exempt categories",
        "试读频道" => "Preview channel",
        "触发条件" => "Trigger conditions",
        "角色颜色" => "Role color",
        "角色图标" => "Role icon",
        "角色名称" => "Role name",
        "节假日策略" => "Holiday policy",
        "节假日日期在页面下方维护；绝对时间窗口仍优先" => "Holiday dates are managed below; absolute windows still take priority",
        "节假日例外" => "Holiday exceptions",
        "自动保存" => "Auto-save",
        "翻译目标语言" => "Translation target language",
        "统计该成员在服务器内的消息；时间窗按秒" => "Counts this member's messages in the server; window is in seconds",
        "简介至少 20 字；审核通过后才会出现在公开目录。" => "Description must be at least 20 characters; it appears in the public directory after approval.",
        "窗口内没有值班记录。" => "No shifts in this window.",
        "留空使用默认欢迎语；支持 {user} 与 {server}。" => "Leave empty for the default welcome message; supports {user} and {server}.",
        "用验证器录入下面的密钥（或打开 otpauth 链接），再输入 6 位验证码。" => "Add the key below to your authenticator (or open the otpauth link), then enter the 6-digit code.",
        "生成后链接直接写入剪贴板" => "The link is copied to the clipboard after generation",
        "现有命令" => "Existing commands",
        "点每行右侧按钮循环切换：继承 → 允许 → 拒绝；变更会写入审核日志。" => "Click the button on each row to cycle Inherit → Allow → Deny; changes are written to the audit log.",
        "点成员行加入 / 移除该角色；未分配角色的成员归入「在线 / 离线」" => "Click a member row to add or remove this role; members without roles are grouped under Online / Offline",
        "点击表情恢复" => "Click an emoji to restore it",
        "点击色块立即生效，无需保存" => "Click a swatch to apply immediately; no save needed",
        "点击成员选择/取消；备注同时用于兜底与轮班" => "Click a member to select or deselect; notes are used for fallback and shifts",
        "深色 / 浅色会立即切换整界面配色；「跟随系统」在 Demo 中等同深色。" => "Light/dark applies instantly; Follow system behaves like dark in the demo.",
        "消息频率规则" => "Message rate rules",
        "浮层展开状态、输入框焦点、正在播放的语音连接不做持久化；草稿与通话状态也只在本次运行内有效。" => "Overlay open state, input focus, and active voice connections are not persisted; drafts and call state last only for this run.",
        "浏览位置只记录每个会话顶部消息的 id，不包含消息正文；清除后下次打开会话会回到最新。" => "Browse position only stores the top message ID of each conversation, not message content; after clearing, conversations open at the latest message.",
        "没有符合条件的举报" => "No reports match the filters",
        "没有符合搜索条件的应用。" => "No apps match the search.",
        "每日星期" => "Days of week",
        "每日时段" => "Daily hours",
        "正在加载统计数据…" => "Loading statistics…",
        "正在加载日历…" => "Loading calendar…",
        "横幅展示在发现页服务器详情顶部。" => "The banner appears at the top of the server detail page in Discover.",
        "模板与当前权限一致。" => "The template matches current permissions.",
        "权限差异" => "Permission diff",
        "机器人" => "Bots",
        "未来 30 天还没有轮班安排。" => "No shifts scheduled for the next 30 days.",
        "服务器简介" => "Server description",
        "有效期" => "Validity period",
        "最近一次操作" => "Last action",
        "最大使用次数" => "Maximum uses",
        "暂无自定义角色" => "No custom roles",
        "暂无申诉。被封禁用户可从发现页加入失败弹窗提交。" => "No appeals. Banned users can submit one from the join-failure dialog in Discover.",
        "暂无文本频道" => "No text channels",
        "暂无已移除的表情" => "No removed emojis",
        "暂无安全审计记录。" => "No security audit records yet.",
        "暂无分类" => "No categories",
        "显示在邀请页与服务器信息中，留空则保持原简介" => "Shown on the invite page and server info; leave empty to keep the current description",
        "新成员加入时自动获得所选角色，最多 10 个。" => "New members automatically receive the selected roles (up to 10).",
        "新建规则" => "New rule",
        "新建命令" => "New command",
        "撤销后链接立即失效；已过期 / 已用完的记录只作为留档" => "The link stops working immediately; expired or used-up records remain for reference",
        "提及规则" => "Mention rules",
        "提交后会通过账号邮箱联系你" => "We will contact you via your account email after submission",
        "按 Enter 或点保存生效；改名会同步迁移该服务器的消息记录与分类折叠状态" => "Press Enter or click Save; renaming also migrates this server's messages and category collapse state",
        "按 Enter 或点保存生效；改名会同步到成员与成员栏分组" => "Press Enter or click Save; renaming syncs to members and member-list groups",
        "持有期间对应内容不会被删除；需要 MANAGE_SERVER。" => "Held content is not deleted during the hold; requires MANAGE_SERVER.",
        "拥有任一豁免角色的成员不参与该规则扫描" => "Members with any exempt role are excluded from this rule",
        "手机号" => "Phone number",
        "成员可在服务器菜单中自行领取这些角色。" => "Members can claim these roles from the server menu.",
        "成员" => "Members",
        "恢复示例数据会删除本地快照并清空所有改动（消息、频道、好友、资料），且无法撤销。" => "Restoring sample data deletes the local snapshot and clears all changes (messages, channels, friends, profile). This cannot be undone.",
        "恢复码（只显示一次，请妥善保存）：" => "Recovery codes (shown once; store them safely):",
        "快照文件" => "Snapshot file",
        "快捷键与鼠标操作会随新功能持续补充。" => "Shortcuts and mouse actions will grow with new features.",
        "徽标取名称首字符，改名后自动更新" => "The badge uses the first character of the name and updates when renamed",
        "当前状态" => "Current status",
        "当前没有法务持有" => "No legal holds",
        "当前没有待审服务器。" => "No servers awaiting review.",
        "当前没有待审应用。" => "No apps awaiting review.",
        "当前服务器没有角色，请先在「角色」分类创建" => "This server has no roles; create one under Roles first",
        "开始与结束相同表示全天免打扰；未选任何日期时不会生效。仅抑制消息提示音，未读、收件箱、角标与来电铃声不受影响。" => "Same start and end means all-day DND; no selected days means disabled. Only message sounds are suppressed; unread, inbox, badges, and ringtones are unaffected.",
        "应用目录" => "App directory",
        "已记忆会话" => "Remembered sessions",
        "左侧选择或新建一条规则" => "Select or create a rule on the left",
        "左侧选择一个角色，或点「新建」创建一个新角色" => "Select a role on the left, or click New to create one",
        "导出账号数据" => "Export account data",
        "导出当前服务器角色、权限矩阵与频道覆盖；在另一台服务器从剪贴板导入。同名角色会合并，缺失角色自动创建。" => "Export this server's roles, permission matrix, and channel overrides; import from the clipboard on another server. Same-name roles merge and missing roles are created.",
        "导出内容" => "Export contents",
        "定时生效" => "Active during scheduled hours",
        "域名逗号分隔；单条链接数上限 0 = 不限制" => "Separate domains with commas; max links per message 0 = unlimited",
        "自动预览图片附件" => "Auto-preview image attachments",
        "在消息中自动加载图片附件的缩略图；关闭后仅显示占位，点击卡片仍可查看。" => "Automatically load thumbnails for image attachments; when off, only a placeholder is shown and tapping the card still opens the preview.",
        "关闭后不会自动请求图片缩略图，可减少流量与误加载；点击附件卡片仍会按需加载预览。" => "When off, thumbnails are not requested automatically, saving bandwidth and avoiding unwanted loads; tapping an attachment card still loads the preview on demand.",
        "回车添加关键词；消息命中任一关键词即触发动作" => "Press Enter to add a keyword; a message matching any keyword triggers the action",
        "回复模板可用 {args} 插入参数，例如：开始部署 {args}" => "Reply templates can use {args}, e.g. Start deploy {args}",
        "命中后动作" => "Action on match",
        "只保留最近 200 条" => "Keep only the latest 200",
        "发现页上架" => "Listed in Discover",
        "单条消息达到该提及数即触发" => "Triggers when a single message reaches this mention count",
        "创建邀请链接" => "Create invite link",
        "分类下所有频道都不参与该规则扫描" => "All channels in the category are excluded from this rule",
        "内容规模" => "Content size",
        "关键词" => "Keywords",
        "值班联系人" => "On-call contact",
        "值班时长" => "Shift length",
        "修改密码会撤销其它设备会话。" => "Changing the password revokes sessions on other devices.",
        "你还没有提交过工单。" => "You haven't submitted any tickets yet.",
        "位置文件" => "Location file",
        "仅影响消息翻译的目标语言，不改变界面语言。" => "Only changes the target language for message translation, not the UI language.",
        "不选表示每天；仅在填写每日时段后生效" => "No selection means every day; only applies after daily hours are set",
        "emoji 或短文本，最多 32 个字符；留空恢复颜色圆点" => "Emoji or short text, up to 32 characters; leave empty to restore the color dot",
        "UTC HH:MM；同时留空表示每天生效；支持跨午夜" => "UTC HH:MM; leave both empty for all day; crossing midnight is supported",
        "ISO 8601，留空表示不限制；按 UTC 解释无时区时间" => "ISO 8601; leave empty for no limit; times without a zone are UTC",
        "Demo 里只有你能加成或撤销，其他人是种子数据。" => "In the demo only you can boost or undo; others are seeded data.",
        "0 表示不自动清理。" => "0 means never auto-clean.",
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
        "5 分钟" => "5 minutes",
        "10 分钟" => "10 minutes",
        "2 小时" => "2 hours",
        "明天" => "Tomorrow",
        "3 天" => "3 days",
        "请输入 1–10080 分钟" => "Enter 1–10080 minutes",
        "清空最近" => "Clear recent",
        "确认清空" => "Confirm clear",
        "图片缓存" => "Image cache",
        "已缓存图片" => "Cached images",
        "清空图片缓存" => "Clear image cache",
        "已清空图片缓存" => "Image cache cleared",
        "图片缓存已为空" => "Image cache is already empty",
        "清空收藏" => "Clear favorites",
        "最新在前" => "Newest first",
        "停留最长" => "Longest stay",
        "最长通话" => "Longest call",
        "全部分类" => "All categories",
        "副本" => "Duplicate",
        "已复制活动草稿，可调整后创建" => "Event copied to a draft; adjust and create",
        "社区" => "Community",
        "已复制活动信息" => "Event info copied",
        "报名" => "Going",
        "取消报名" => "Not going",
        "开始时间" => "Start time",
        "持续时间" => "Duration",
        "已接通" => "Connected",
        "未接来电" => "Missed call",
        "已取消" => "Cancelled",
        "全部取消" => "Cancel all",
        "已取消全部提醒" => "All reminders canceled",
        "离线状态无法取消提醒" => "Reminders cannot be canceled while offline",
        "离线状态无法取消定时消息" => "Scheduled messages cannot be canceled while offline",
        "已更新定时消息" => "Scheduled message updated",
        "消息不能为空" => "Message cannot be empty",
        "离线状态无法修改定时消息" => "Scheduled messages cannot be edited while offline",
        "提前 10 分钟" => "10 min earlier",
        "延后 10 分钟" => "Delay 10 min",
        "发送时间至少需在 10 秒后" => "Send time must be at least 10 seconds from now",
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
        "收起原文" => "Hide original",
        "查看原文" => "Show original",
        "作用于本次运行已加载的消息；新消息默认隐藏原文。" => "Applies to messages loaded in this session; new messages stay hidden.",
        "全部收起原文" => "Hide all originals",
        "全部展开原文" => "Show all originals",
        "开启后已翻译消息只显示译文，原文仍可通过关闭开关查看。" => "Translated messages show only the translation; turn this off to see the original.",
        "收藏" => "Favorites",
        "收藏频道" => "Favorite channel",
        "取消收藏频道" => "Unfavorite channel",
        "收藏频道同步失败" => "Failed to sync favorites",
        "收藏上移" => "Move favorite up",
        "收藏下移" => "Move favorite down",
        "收藏排序同步失败" => "Failed to sync favorite order",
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
        "搜索消息请求" => "Search message requests",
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
        "邀请发言" => "Invite to speak",
        "降为听众" => "Move to audience",
        "申请发言失败" => "Failed to request to speak",
        "Stage 操作失败" => "Stage action failed",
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
        "搜索定时消息" => "Search scheduled messages",
        "搜索置顶消息" => "Search pinned messages",
        "搜索话题回复" => "Search thread replies",
        "搜索编辑历史" => "Search edit history",
        "搜索已读读者" => "Search readers",
        "没有匹配的读者。" => "No matching readers.",
        "没有匹配的版本。" => "No matching versions.",
        "没有匹配的回复。" => "No matching replies.",
        "搜索我的应用" => "Search my apps",
        "没有匹配的应用。" => "No matching apps.",
        "搜索待审应用" => "Search pending apps",
        "搜索待审服务器" => "Search pending servers",
        "搜索邀请链接" => "Search invite links",
        "搜索表情" => "Search emoji",
        "没有匹配的表情" => "No matching emoji",
        "搜索命令" => "Search commands",
        "搜索举报" => "Search reports",
        "搜索规则" => "Search rules",
        "搜索加入申请" => "Search join requests",
        "搜索工单" => "Search tickets",
        "搜索已登录设备" => "Search active sessions",
        "搜索模板" => "Search templates",
        "搜索权限模板" => "Search permission templates",
        "搜索机器人" => "Search bots",
        "没有匹配的机器人。" => "No matching bots.",
        "搜索 Webhook" => "Search webhooks",
        "搜索事件订阅" => "Search event subscriptions",
        "搜索申诉" => "Search appeals",
        "搜索法务持有" => "Search legal holds",
        "搜索角色" => "Search roles",
        "搜索已静音来源" => "Search muted sources",
        "搜索成员" => "Search members",
        "搜索已静音成员" => "Search muted members",
        "搜索语音消息" => "Search voice messages",
        "搜索群成员" => "Search group members",
        "搜索频道" => "Search channels",
        "没有匹配的频道。" => "No matching channels.",
        "没有匹配的参与者。" => "No matching participants.",
        "没有匹配的语音消息。" => "No matching voice messages.",
        "没有匹配的已静音成员。" => "No matching muted members.",
        "没有匹配的成员。" => "No matching members.",
        "没有匹配的已静音来源。" => "No matching muted sources.",
        "没有匹配的角色。" => "No matching roles.",
        "没有匹配的法务持有。" => "No matching legal holds.",
        "没有匹配的申诉。" => "No matching appeals.",
        "没有匹配的事件订阅。" => "No matching event subscriptions.",
        "没有匹配的 Webhook。" => "No matching webhooks.",
        "没有匹配的权限模板。" => "No matching permission templates.",
        "没有匹配的模板。" => "No matching templates.",
        "没有匹配的已登录设备。" => "No matching active sessions.",
        "没有匹配的工单。" => "No matching tickets.",
        "没有匹配的加入申请。" => "No matching join requests.",
        "没有匹配的规则" => "No matching rules",
        "没有匹配的举报" => "No matching reports",
        "没有匹配的命令" => "No matching commands",
        "没有匹配的邀请链接" => "No matching invite links",
        "没有匹配的待审服务器。" => "No matching pending servers.",
        "没有匹配的待审应用。" => "No matching pending apps.",
        "没有匹配的置顶消息" => "No matching pinned messages",
        "没有匹配的定时消息" => "No matching scheduled messages",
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
        "没有匹配的请求" => "No matching requests",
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
        "编辑定时消息" => "Edit scheduled message",
        "Enter 保存" => "Enter to save",
        "编辑活动" => "Edit event",
        "保存活动" => "Save event",
        "我发起的" => "Hosted by me",
        "已结束的活动不能编辑" => "Ended events cannot be edited",
        "只有活动发起人或管理员可以删除活动" => "Only the event host or an admin can delete this event",
        "确定删除该活动？" => "Delete this event?",
        "批量管理" => "Batch manage",
        "退出批量" => "Exit batch",
        "全选" => "Select all",
        "已选" => "Selected",
        "删除所选" => "Delete selected",
        "确认删除" => "Confirm delete",
        "没有可导出的活动" => "No events to export",
        "请先选择要删除的活动" => "Select events to delete first",
        "只有活动发起人可以编辑" => "Only the event host can edit",
        "活动不存在或已被删除" => "The event no longer exists",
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
        "开启后默认静音，按住所选按键临时开麦；输入框聚焦时不触发。" => "Start muted; hold the chosen key to talk temporarily. Ignored while typing.",
        "按键说话按键" => "Push-to-talk key",
        "可选按键：V / B / N / T" => "Available keys: V / B / N / T",
        "松手延迟" => "Release delay",
        "请按下新按键…（Esc 取消）" => "Press a new key… (Esc to cancel)",
        "点击切换后按下需要的键录制，可带 Ctrl/Alt/Shift/Cmd 修饰键（Esc 取消）；松手延迟为松开后保持开麦的时长。" => "Click Switch then press a key to record, optionally with Ctrl/Alt/Shift/Cmd (Esc cancels); release delay keeps the mic open briefly after release.",
        "邀请好友到语音频道" => "Invite friends to voice channel",
        "邀请附言（可选）" => "Invite note (optional)",
        "发送邀请" => "Send invite",
        "暂无好友可邀请" => "No friends to invite",
        "搜索好友" => "Search friends",
        "没有匹配的好友" => "No matching friends",
        "搜索参与者" => "Search participants",
        "没有匹配的参与者" => "No matching participants",
        "仅看在线" => "Online only",
        "暂无在线好友" => "No online friends",
        "搜索音效" => "Search sounds",
        "没有匹配的音效" => "No matching sounds",
        "最近播放" => "Recently played",
        "仅看收藏" => "Favorites only",
        "暂无收藏音效，点击 ☆ 收藏" => "No favorite sounds yet; tap ☆ to add",
        "最近邀请" => "Recent invites",
        "最近搜索" => "Recent searches",
        "快捷筛选" => "Quick filters",
        "清除全部" => "Clear all",
        "有图片" => "With image",
        "有附件" => "With attachment",
        "有链接" => "With link",
        "有回应" => "With reactions",
        "已编辑" => "Edited",
        "已静音的通知来源" => "Muted notification sources",
        "没有被静音的通知来源" => "No muted notification sources",
        "全部取消静音" => "Unmute all",
        "本地静音的成员" => "Locally muted members",
        "没有本地静音的成员" => "No locally muted members",
        "全部取消本地静音" => "Unmute all locally",
        "提前 5 分钟" => "5 minutes before",
        "提前 2 小时" => "2 hours before",
        "已在频道" => "Already in channel",
        "已邀请" => "Invited",
        "邀请全部在线" => "Invite all online",
        "没有可邀请的在线好友" => "No online friends to invite",
        "该好友已在当前语音频道" => "This friend is already in the current voice channel",
        "离线模式无法发送语音邀请" => "Voice invites are unavailable offline",
        "找不到该好友的私信会话" => "Could not find a DM conversation with this friend",
        "正在发送邀请…" => "Sending invite…",
        "服务端未返回邀请码" => "Server did not return an invite code",
        "待审队列" => "Review queue",
        "快捷键" => "Keybinds",
        "我的工单" => "My tickets",
        "我的应用" => "My apps",
        "抑制扬声器外放被麦克风重新采集的回声。" => "Suppress echo from speakers picked up by the microphone.",
        "抑制键盘、风扇与环境噪声。" => "Suppress keyboard, fan and ambient noise.",
        "按键说话" => "Push to talk",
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

/// 设置搜索的补充关键词：覆盖功能名、同义词与常见英文。
pub fn settings_section_keywords(
    language: Language,
    section: SettingsSection,
) -> &'static str {
    match (language, section) {
        (Language::Zh, SettingsSection::Account) => "账户 账号 密码 邮箱 验证 会话 2fa 安全 头像 简介",
        (Language::En, SettingsSection::Account) => "account profile password email verification sessions 2fa avatar bio",
        (Language::Zh, SettingsSection::Privacy) => "隐私 屏蔽 安全 会话 登录",
        (Language::En, SettingsSection::Privacy) => "privacy blocked security sessions login",
        (Language::Zh, SettingsSection::Appearance) => "外观 主题 深色 浅色 紧凑 时间戳",
        (Language::En, SettingsSection::Appearance) => "appearance theme dark light compact timestamps",
        (Language::Zh, SettingsSection::ServerFolders) => "服务器 文件夹 分组 颜色 排序",
        (Language::En, SettingsSection::ServerFolders) => "server folders groups color order",
        (Language::Zh, SettingsSection::VoiceVideo) => "声音 语音 视频 麦克风 摄像头 音量 降噪 回声",
        (Language::En, SettingsSection::VoiceVideo) => "voice video mic camera volume noise echo",
        (Language::Zh, SettingsSection::Notifications) => "通知 免打扰 静音 提示音 角标",
        (Language::En, SettingsSection::Notifications) => "notifications dnd mute sound badge quiet",
        (Language::Zh, SettingsSection::TextImage) => "文字 图片 表情 预览 附件",
        (Language::En, SettingsSection::TextImage) => "text image emoji preview attachments",
        (Language::Zh, SettingsSection::Keybinds) => "快捷键 键盘 鼠标",
        (Language::En, SettingsSection::Keybinds) => "shortcuts keyboard mouse",
        (Language::Zh, SettingsSection::Language) => "语言 翻译 中文 英文",
        (Language::En, SettingsSection::Language) => "language translation translate chinese english",
        (Language::Zh, SettingsSection::Data) => "数据 存储 导出 删除 账号",
        (Language::En, SettingsSection::Data) => "data storage export delete account",
        (Language::Zh, SettingsSection::Support) => "支持 工单 状态 帮助",
        (Language::En, SettingsSection::Support) => "support ticket status help",
        (Language::Zh, SettingsSection::Developer) => "开发者 应用 机器人",
        (Language::En, SettingsSection::Developer) => "developer apps bots",
        (Language::Zh, SettingsSection::AppReview) => "应用 审核 上架",
        (Language::En, SettingsSection::AppReview) => "app review listing",
        (Language::Zh, SettingsSection::ServerReview) => "服务器 审核 上架",
        (Language::En, SettingsSection::ServerReview) => "server review listing",
        (Language::Zh, SettingsSection::TemplateReview) => "模板 审核 举报 下架",
        (Language::En, SettingsSection::TemplateReview) => "template review report takedown",
        (Language::Zh, SettingsSection::OpsDashboard) => "运营 看板 指标",
        (Language::En, SettingsSection::OpsDashboard) => "ops dashboard metrics",
    }
}

/// 设置搜索匹配：中英文标题与关键词都参与，空查询匹配全部。
pub fn settings_section_matches(section: SettingsSection, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return true;
    }
    [Language::Zh, Language::En].iter().any(|language| {
        settings_section_label(*language, section)
            .to_lowercase()
            .contains(&query)
            || settings_section_keywords(*language, section)
                .to_lowercase()
                .contains(&query)
    })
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
        SettingsSection::TemplateReview => "settings.template_review",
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
        assert_eq!(
            super::en_ui("搜索消息请求"),
            Some("Search message requests")
        );
        assert_eq!(super::en_ui("没有匹配的请求"), Some("No matching requests"));
        assert_eq!(
            super::en_ui("搜索定时消息"),
            Some("Search scheduled messages")
        );
        assert_eq!(
            super::en_ui("搜索置顶消息"),
            Some("Search pinned messages")
        );
        assert_eq!(
            super::en_ui("搜索话题回复"),
            Some("Search thread replies")
        );
        assert_eq!(
            super::en_ui("搜索编辑历史"),
            Some("Search edit history")
        );
        assert_eq!(super::en_ui("搜索已读读者"), Some("Search readers"));
        assert_eq!(
            super::en_ui("没有匹配的读者。"),
            Some("No matching readers.")
        );
        assert_eq!(
            super::en_ui("没有匹配的版本。"),
            Some("No matching versions.")
        );
        assert_eq!(
            super::en_ui("没有匹配的回复。"),
            Some("No matching replies.")
        );
        assert_eq!(
            super::en_ui("没有匹配的置顶消息"),
            Some("No matching pinned messages")
        );
        assert_eq!(super::en_ui("搜索我的应用"), Some("Search my apps"));
        assert_eq!(
            super::en_ui("没有匹配的应用。"),
            Some("No matching apps.")
        );
        assert_eq!(super::en_ui("搜索待审应用"), Some("Search pending apps"));
        assert_eq!(
            super::en_ui("搜索待审服务器"),
            Some("Search pending servers")
        );
        assert_eq!(
            super::en_ui("搜索邀请链接"),
            Some("Search invite links")
        );
        assert_eq!(super::en_ui("搜索表情"), Some("Search emoji"));
        assert_eq!(super::en_ui("没有匹配的表情"), Some("No matching emoji"));
        assert_eq!(super::en_ui("搜索命令"), Some("Search commands"));
        assert_eq!(super::en_ui("搜索举报"), Some("Search reports"));
        assert_eq!(super::en_ui("搜索规则"), Some("Search rules"));
        assert_eq!(
            super::en_ui("搜索加入申请"),
            Some("Search join requests")
        );
        assert_eq!(super::en_ui("搜索工单"), Some("Search tickets"));
        assert_eq!(
            super::en_ui("搜索已登录设备"),
            Some("Search active sessions")
        );
        assert_eq!(super::en_ui("搜索模板"), Some("Search templates"));
        assert_eq!(
            super::en_ui("搜索权限模板"),
            Some("Search permission templates")
        );
        assert_eq!(super::en_ui("搜索机器人"), Some("Search bots"));
        assert_eq!(super::en_ui("没有匹配的机器人。"), Some("No matching bots."));
        assert_eq!(super::en_ui("搜索 Webhook"), Some("Search webhooks"));
        assert_eq!(
            super::en_ui("搜索事件订阅"),
            Some("Search event subscriptions")
        );
        assert_eq!(super::en_ui("搜索申诉"), Some("Search appeals"));
        assert_eq!(
            super::en_ui("搜索法务持有"),
            Some("Search legal holds")
        );
        assert_eq!(super::en_ui("搜索角色"), Some("Search roles"));
        assert_eq!(
            super::en_ui("搜索已静音来源"),
            Some("Search muted sources")
        );
        assert_eq!(super::en_ui("搜索成员"), Some("Search members"));
        assert_eq!(
            super::en_ui("搜索已静音成员"),
            Some("Search muted members")
        );
        assert_eq!(
            super::en_ui("搜索语音消息"),
            Some("Search voice messages")
        );
        assert_eq!(
            super::en_ui("搜索群成员"),
            Some("Search group members")
        );
        assert_eq!(super::en_ui("搜索频道"), Some("Search channels"));
        assert_eq!(
            super::en_ui("没有匹配的频道。"),
            Some("No matching channels.")
        );
        assert_eq!(
            super::en_ui("没有匹配的参与者。"),
            Some("No matching participants.")
        );
        assert_eq!(
            super::en_ui("没有匹配的语音消息。"),
            Some("No matching voice messages.")
        );
        assert_eq!(
            super::en_ui("没有匹配的已静音成员。"),
            Some("No matching muted members.")
        );
        assert_eq!(
            super::en_ui("没有匹配的成员。"),
            Some("No matching members.")
        );
        assert_eq!(
            super::en_ui("没有匹配的已静音来源。"),
            Some("No matching muted sources.")
        );
        assert_eq!(
            super::en_ui("没有匹配的角色。"),
            Some("No matching roles.")
        );
        assert_eq!(
            super::en_ui("没有匹配的法务持有。"),
            Some("No matching legal holds.")
        );
        assert_eq!(
            super::en_ui("没有匹配的申诉。"),
            Some("No matching appeals.")
        );
        assert_eq!(
            super::en_ui("没有匹配的事件订阅。"),
            Some("No matching event subscriptions.")
        );
        assert_eq!(
            super::en_ui("没有匹配的 Webhook。"),
            Some("No matching webhooks.")
        );
        assert_eq!(
            super::en_ui("没有匹配的权限模板。"),
            Some("No matching permission templates.")
        );
        assert_eq!(
            super::en_ui("没有匹配的模板。"),
            Some("No matching templates.")
        );
        assert_eq!(
            super::en_ui("没有匹配的已登录设备。"),
            Some("No matching active sessions.")
        );
        assert_eq!(
            super::en_ui("没有匹配的工单。"),
            Some("No matching tickets.")
        );
        assert_eq!(
            super::en_ui("没有匹配的加入申请。"),
            Some("No matching join requests.")
        );
        assert_eq!(super::en_ui("没有匹配的规则"), Some("No matching rules"));
        assert_eq!(super::en_ui("没有匹配的举报"), Some("No matching reports"));
        assert_eq!(super::en_ui("没有匹配的命令"), Some("No matching commands"));
        assert_eq!(
            super::en_ui("没有匹配的邀请链接"),
            Some("No matching invite links")
        );
        assert_eq!(
            super::en_ui("没有匹配的待审服务器。"),
            Some("No matching pending servers.")
        );
        assert_eq!(
            super::en_ui("没有匹配的待审应用。"),
            Some("No matching pending apps.")
        );
        assert_eq!(
            super::en_ui("没有匹配的定时消息"),
            Some("No matching scheduled messages")
        );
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
        assert_eq!(super::en_ui("关键词"), Some("Keywords"));
        assert_eq!(super::en_ui("验证等级"), Some("Verification level"));
        assert_eq!(
            super::en_ui("当前没有待审服务器。"),
            Some("No servers awaiting review.")
        );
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
    fn settings_search_matches_keywords_in_both_languages() {
        use crate::app::SettingsSection;
        assert!(super::settings_section_matches(
            SettingsSection::Notifications,
            "免打扰"
        ));
        assert!(super::settings_section_matches(
            SettingsSection::Language,
            "translate"
        ));
        assert!(super::settings_section_matches(
            SettingsSection::ServerFolders,
            "文件夹"
        ));
        assert!(super::settings_section_matches(
            SettingsSection::VoiceVideo,
            "麦克风"
        ));
        assert!(!super::settings_section_matches(
            SettingsSection::Account,
            "no-such-section"
        ));
        assert!(super::settings_section_matches(
            SettingsSection::Account,
            "   "
        ));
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
