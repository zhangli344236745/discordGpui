//! 发现页入群问题弹层：填写回答后提交加入申请。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::create_dialog::dialog;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{Size, Sizable};

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let question = app
        .discover_join_prompt
        .and_then(|index| app.discover_servers.get(index))
        .map(|entry| format!("{} · {}", entry.name, entry.join_question))
        .unwrap_or_default();
    dialog(
        crate::i18n::t("回答入群问题"),
        question,
        "填写你的回答",
        crate::i18n::t("提交申请"),
        IconName::MessageSquare,
        <Input as Sizable>::with_size(Input::new(&app.discover_join_answer_input), Size::Large)
            .w_full(),
        "discover-join-answer",
        move |this, window, cx| this.submit_discover_join_answer(window, cx),
        move |this, _, cx| this.close_discover_join_prompt(cx),
        cx,
    )
}
