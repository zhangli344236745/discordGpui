//! 拒绝加入申请弹层：可填写理由，理由随通知发送给申请人。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::create_dialog::dialog;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{Size, Sizable};

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    dialog(
        crate::i18n::t("拒绝加入申请"),
        crate::i18n::t("拒绝理由会随通知发送给申请人；24 小时内不能再次申请。"),
        "拒绝理由（可选）",
        crate::i18n::t("拒绝"),
        IconName::UserX,
        <Input as Sizable>::with_size(Input::new(&app.join_reject_reason_input), Size::Large)
            .w_full(),
        "join-reject-dialog",
        move |this, window, cx| this.submit_join_reject(window, cx),
        move |this, _, cx| this.close_join_reject(cx),
        cx,
    )
}
