//! 语音频道状态编辑弹层：空值清空，最多 100 字。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::create_dialog::dialog;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{Size, Sizable};

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let subtitle = match &app.voice_status_notice {
        Some(notice) => format!("#{} · {notice}", app.edit_voice_status_target),
        None => format!(
            "#{} · 显示在频道下方；留空即可清除。",
            app.edit_voice_status_target
        ),
    };
    dialog(
        crate::i18n::t("设置语音频道状态"),
        subtitle,
        "语音频道状态（最多 100 字）",
        crate::i18n::t("保存"),
        IconName::MessageSquare,
        <Input as Sizable>::with_size(Input::new(&app.voice_status_input), Size::Large).w_full(),
        "voice-status",
        |this, window, cx| this.save_voice_channel_status(window, cx),
        |this, _, _| this.close_voice_status_editor(),
        cx,
    )
}
