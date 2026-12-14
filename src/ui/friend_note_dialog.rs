//! 好友备注弹层：仅自己可见，留空保存即清除。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::create_dialog::dialog;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{Size, Sizable};

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let subtitle = format!(
        "{} · {}",
        app.friend_note_label,
        crate::i18n::t("备注仅你可见；留空保存即清除。")
    );

    dialog(
        crate::i18n::t("好友备注"),
        subtitle,
        "备注（留空清除）",
        crate::i18n::t("保存"),
        IconName::NotebookPen,
        <Input as Sizable>::with_size(Input::new(&app.friend_note_input), Size::Large).w_full(),
        "friend-note-dialog",
        move |this, window, cx| this.save_friend_note(window, cx),
        move |this, _, cx| this.close_friend_note(cx),
        cx,
    )
}
