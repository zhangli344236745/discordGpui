//! 群组来电邀请浮层：加入或忽略。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::theme::palette;
use crate::ui::{avatar, ico};

use gpui_kit::assets::IconName;
use gpui_kit::component::{h_flex, v_flex, Size};
use gpui_kit::prelude::FluentBuilder as _;

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    let Some(call) = app.group_call_invite.clone() else {
        return div().into_any_element();
    };
    let group = app
        .group_dms
        .iter()
        .find(|group| group.id == call.group_id)
        .cloned();
    let group_name = group
        .as_ref()
        .map(|group| group.name.clone())
        .unwrap_or_else(|| "群组通话".into());
    let starter = group
        .as_ref()
        .and_then(|group| {
            group
                .members
                .iter()
                .find(|m| m.id == call.started_by)
                .map(|m| m.name.clone())
        })
        .or_else(|| {
            call.participants
                .iter()
                .find(|m| m.id == call.started_by)
                .map(|m| m.name.clone())
        })
        .unwrap_or_else(|| "有人".into());

    div()
        .absolute()
        .top(px(16.))
        .right(px(16.))
        .w(px(320.))
        .p_3()
        .gap_2()
        .rounded(px(10.))
        .bg(rgb(palette::bg_sidebar()))
        .border_1()
        .border_color(rgb(palette::accent()))
        .shadow_lg()
        .id("group-call-invite")
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .w(px(38.))
                        .h(px(38.))
                        .rounded_full()
                        .bg(rgb(palette::accent()))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(rgb(palette::WHITE))
                        .child(ico(IconName::Phone, Size::Small)),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_0p5()
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::text_primary()))
                                .child(format!(
                                    "{} 发起群组{}",
                                    starter,
                                    if call.kind == "video" { "视频通话" } else { "语音通话" }
                                )),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_secondary()))
                                .child(format!(
                                    "{} · {} 人",
                                    group_name,
                                    call.participants.len()
                                )),
                        )
                        .when(app.group_invite_seconds > 0, |el| {
                            el.child(
                                div()
                                    .text_size(px(9.5))
                                    .text_color(rgb(palette::text_dim()))
                                    .child(format!(
                                        "{} 秒后自动忽略",
                                        app.group_invite_seconds
                                    )),
                            )
                        }),
                )
                .child(avatar(
                    starter.chars().next().unwrap_or('?'),
                    palette::accent(),
                    px(30.),
                    true,
                )),
        )
        .child(
            h_flex()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .h(px(30.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::success()))
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::WHITE))
                        .id("group-call-invite-join")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.accept_group_call_invite(window, cx);
                        }))
                        .child(crate::i18n::t("加入")),
                )
                .child(
                    div()
                        .flex_1()
                        .h(px(30.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_channel_hover()))
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_secondary()))
                        .id("group-call-invite-ignore")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.dismiss_group_call_invite(cx);
                        }))
                        .child(crate::i18n::t("忽略")),
                ),
        )
        .into_any_element()
}
