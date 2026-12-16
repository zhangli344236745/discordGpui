//! 清理旧审核备注弹层：输入天数后删除早于该天数的备注。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::create_dialog::dialog;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{Size, Sizable};

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    dialog(
        crate::i18n::t("清理旧审核备注"),
        crate::i18n::t("删除早于指定天数的审核备注，不可撤销。"),
        "天数（1–3650）",
        crate::i18n::t("清理"),
        IconName::Trash,
        <Input as Sizable>::with_size(Input::new(&app.member_notes_prune_input), Size::Large)
            .w_full(),
        "member-notes-prune",
        move |this, window, cx| this.submit_member_notes_prune(window, cx),
        move |this, _, cx| this.close_member_notes_prune(cx),
        cx,
    )
}
