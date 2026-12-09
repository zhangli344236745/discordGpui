//! 封禁申诉弹层：被封禁用户填写原因并提交。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::theme::palette;
use crate::ui::ico;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    if !app.show_appeal {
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
        .id("appeal-backdrop")
        .on_click(cx.listener(|this, _, _, cx| this.close_appeal(cx)))
        .child(
            v_flex()
                .w(px(460.))
                .p_4()
                .gap_3()
                .rounded(px(10.))
                .bg(rgb(palette::bg_chat()))
                .border_1()
                .border_color(rgb(palette::border_default()))
                .shadow_lg()
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(ico(IconName::Shield, Size::Small))
                                .child(
                                    div()
                                        .text_size(px(14.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette::text_primary()))
                                        .child(format!(
                                            "提交申诉 · {}",
                                            app.appeal_server_name
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .w(px(24.))
                                .h(px(24.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(3.))
                                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                .child(ico(IconName::X, Size::XSmall))
                                .id("appeal-close")
                                .on_click(cx.listener(|this, _, _, cx| this.close_appeal(cx))),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(rgb(palette::text_secondary()))
                        .child(crate::i18n::t("说明误封或情况，管理员会在服务器设置中处理。至少 10 个字符。")),
                )
                .child(
                    <Input as Sizable>::with_size(Input::new(&app.appeal_reason_input), Size::Large)
                        .w_full(),
                )
                .when(app.appeal_notice.is_some(), |el| {
                    el.child(
                        div()
                            .text_size(px(11.5))
                            .text_color(rgb(palette::text_secondary()))
                            .child(app.appeal_notice.clone().unwrap_or_default()),
                    )
                })
                .child(
                    h_flex()
                        .justify_end()
                        .gap_2()
                        .child(
                            div()
                                .h(px(30.))
                                .px_3()
                                .flex()
                                .items_center()
                                .rounded(px(5.))
                                .bg(rgb(palette::bg_rail()))
                                .text_size(px(12.))
                                .text_color(rgb(palette::text_primary()))
                                .id("appeal-cancel")
                                .on_click(cx.listener(|this, _, _, cx| this.close_appeal(cx)))
                                .child(crate::i18n::t("取消")),
                        )
                        .child(
                            div()
                                .h(px(30.))
                                .px_4()
                                .flex()
                                .items_center()
                                .rounded(px(5.))
                                .bg(rgb(palette::accent()))
                                .text_size(px(12.))
                                .text_color(rgb(palette::WHITE))
                                .id("appeal-submit")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.submit_appeal(cx);
                                }))
                                .child(crate::i18n::t("提交申诉")),
                        ),
                ),
        )
        .into_any_element()
}
