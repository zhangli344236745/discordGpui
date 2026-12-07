//! 基础国际化：语言枚举、设置项标签与登录页文案。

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
