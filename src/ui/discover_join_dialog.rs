//! 发现页入群问题弹层：填写回答后提交加入申请。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::create_dialog::dialog;
use crate::ui::theme::palette;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{Size, Sizable, v_flex};

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let entry = app
        .discover_join_prompt
        .and_then(|index| app.discover_servers.get(index));
    let server_name = entry.map(|item| item.name.clone()).unwrap_or_default();
    let questions: Vec<String> = entry
        .map(|item| {
            if item.join_questions.is_empty() {
                if item.join_question.trim().is_empty() {
                    Vec::new()
                } else {
                    vec![item.join_question.clone()]
                }
            } else {
                item.join_questions.clone()
            }
        })
        .unwrap_or_default();
    let multiple = questions.len() > 1;
    let subtitle = if multiple {
        if crate::i18n::is_en() {
            format!("{} · {} questions", server_name, questions.len())
        } else {
            format!("{} · {} 个问题", server_name, questions.len())
        }
    } else {
        server_name
    };
    let mut fields = v_flex().w_full().gap_3();
    let no_questions = questions.is_empty();
    for (index, question) in questions.iter().take(3).enumerate() {
        let input = match index {
            0 => &app.discover_join_answer_input,
            1 => &app.discover_join_answer_input_2,
            _ => &app.discover_join_answer_input_3,
        };
        let label = if crate::i18n::is_en() {
            format!("Question {}", index + 1)
        } else {
            format!("问题 {}", index + 1)
        };
        fields = fields.child(
            v_flex()
                .w_full()
                .gap_1()
                .child(
                    div()
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::text_secondary()))
                        .child(label),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(rgb(palette::text_primary()))
                        .child(question.clone()),
                )
                .child(
                    div()
                        .w_full()
                        .mt_1()
                        .rounded(px(6.))
                        .bg(rgb(palette::bg_composer()))
                        .child(
                            <Input as Sizable>::with_size(Input::new(input), Size::Small).w_full(),
                        ),
                ),
        );
    }
    if no_questions {
        fields = fields.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::text_muted()))
                .child(crate::i18n::t("未设置入群问题")),
        );
    }

    dialog(
        crate::i18n::t("回答入群问题"),
        subtitle,
        crate::i18n::t(if multiple {
            "请回答以下问题"
        } else {
            "填写你的回答"
        }),
        crate::i18n::t("提交申请"),
        IconName::MessageSquare,
        fields,
        "discover-join-answer",
        move |this, window, cx| this.submit_discover_join_answer(window, cx),
        move |this, _, cx| this.close_discover_join_prompt(cx),
        cx,
    )
}
