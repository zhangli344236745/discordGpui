//! 语音频道人数上限弹层：0–99，0 表示不限。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::create_dialog::dialog;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{Size, Sizable};

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let subtitle = match &app.voice_limit_notice {
        Some(notice) => format!("#{} · {notice}", app.edit_voice_limit_target),
        None => format!(
            "#{} · 0 表示不限制，最多 99 人。",
            app.edit_voice_limit_target
        ),
    };
    dialog(
        crate::i18n::t("语音频道人数上限"),
        subtitle,
        "0–99（0 表示不限）",
        crate::i18n::t("保存"),
        IconName::Users,
        <Input as Sizable>::with_size(Input::new(&app.voice_limit_input), Size::Large).w_full(),
        "voice-limit",
        |this, window, cx| this.save_channel_user_limit(window, cx),
        |this, _, _| this.close_voice_limit_editor(),
        cx,
    )
}
