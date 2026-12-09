//! 举报消息弹层：填写原因与补充说明，提交到服务器审核队列。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::ico;
use crate::ui::theme::palette;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    if !app.show_report_message {
        return div().into_any_element();
    }
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(rgba(0x000000cc))
        .id("report-message-backdrop")
        .on_click(cx.listener(|this, _, _, cx| this.close_report_message(cx)))
        .child(
            v_flex()
                .w(px(440.))
                .overflow_hidden()
                .rounded(px(10.))
                .bg(rgb(palette::bg_chat()))
                .border_1()
                .border_color(rgb(palette::border_default()))
                .shadow_lg()
                .child(
                    h_flex()
                        .px_4()
                        .h(px(52.))
                        .items_center()
                        .justify_between()
                        .border_b_1()
                        .border_color(rgb(palette::border_default()))
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(ico(IconName::TriangleAlert, Size::Small))
                                .child(
                                    div()
                                        .text_size(px(14.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette::text_primary()))
                                        .child(crate::i18n::t("举报消息")),
                                ),
                        )
                        .child(
                            div()
                                .w(px(26.))
                                .h(px(26.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(4.))
                                .text_color(rgb(palette::text_muted()))
                                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                .child(ico(IconName::X, Size::Small))
                                .id("report-message-close")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.close_report_message(cx);
                                })),
                        ),
                )
                .child(
                    v_flex()
                        .p_4()
                        .gap_3()
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(palette::text_secondary()))
                                .child(crate::i18n::t("举报会进入服务器审核队列，请如实填写原因。")),
                        )
                        .child(
                            <Input as Sizable>::with_size(
                                Input::new(&app.report_reason_input),
                                Size::Small,
                            )
                            .w_full(),
                        )
                        .child(
                            <Input as Sizable>::with_size(
                                Input::new(&app.report_detail_input),
                                Size::Small,
                            )
                            .w_full(),
                        )
                        .when(app.report_notice.is_some(), |el| {
                            el.child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(palette::danger()))
                                    .child(app.report_notice.clone().unwrap_or_default()),
                            )
                        }),
                )
                .child(
                    h_flex()
                        .px_4()
                        .h(px(56.))
                        .items_center()
                        .justify_end()
                        .gap_2()
                        .border_t_1()
                        .border_color(rgb(palette::border_default()))
                        .child(
                            div()
                                .h(px(34.))
                                .px_4()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(4.))
                                .bg(rgb(palette::bg_channel_hover()))
                                .text_size(px(13.))
                                .text_color(rgb(palette::text_secondary()))
                                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                .id("report-message-cancel")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.close_report_message(cx);
                                }))
                                .child(crate::i18n::t("取消")),
                        )
                        .child(
                            div()
                                .h(px(34.))
                                .px_4()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(4.))
                                .bg(rgb(palette::danger()))
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::WHITE))
                                .hover(|el| el.opacity(0.9))
                                .id("report-message-submit")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.submit_report(cx);
                                }))
                                .child(crate::i18n::t("提交举报")),
                        ),
                ),
        )
        .into_any_element()
}
