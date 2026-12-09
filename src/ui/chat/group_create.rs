//! 创建群组私信：名称 + 选择好友（最多 9 人，加上自己共 10 人）。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::theme::palette;
use crate::ui::{avatar, ico};

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    if !app.show_group_create {
        return div().into_any_element();
    }
    let mut members = v_flex().gap_1();
    for friend in &app.friends {
        let Some(user_id) = app.remote.people.get(friend.name).cloned() else {
            continue;
        };
        let selected = app.group_selected_ids.contains(&user_id);
        let toggle_id = user_id.clone();
        members = members.child(
            h_flex()
                .h(px(40.))
                .px_2()
                .gap_2()
                .items_center()
                .rounded(px(4.))
                .bg(if selected {
                    rgb(palette::bg_channel_selected())
                } else {
                    rgb(palette::bg_sidebar())
                })
                .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                .child(avatar(
                    friend.name.chars().next().unwrap_or('?'),
                    friend.color,
                    px(26.),
                    friend.online,
                ))
                .child(
                    div()
                        .flex_1()
                        .text_size(px(13.))
                        .text_color(rgb(palette::text_primary()))
                        .child(friend.name),
                )
                .when(selected, |el| {
                    el.child(ico(IconName::Check, Size::XSmall))
                })
                .id(format!("group-pick-{user_id}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.toggle_group_member(toggle_id.clone(), cx);
                })),
        );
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
        .id("group-create-backdrop")
        .on_click(cx.listener(|this, _, _, cx| this.close_group_create(cx)))
        .child(
            v_flex()
                .w(px(460.))
                .max_h(px(560.))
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
                                .child(ico(IconName::Users, Size::Small))
                                .child(
                                    div()
                                        .text_size(px(14.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette::text_primary()))
                                        .child(crate::i18n::t("创建群组私信")),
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
                                .id("group-create-close")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.close_group_create(cx);
                                })),
                        ),
                )
                .child(
                    v_flex()
                        .p_4()
                        .gap_3()
                        .when(app.group_notice.is_some(), |el| {
                            let notice = app.group_notice.clone().unwrap_or_default();
                            el.child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(palette::danger()))
                                    .child(notice),
                            )
                        })

                        .child(
                            <Input as Sizable>::with_size(
                                Input::new(&app.group_name_input),
                                Size::Small,
                            )
                            .w_full(),
                        )
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(rgb(palette::text_dim()))
                                .child(format!(
                                    "选择成员（已选 {} / 9）",
                                    app.group_selected_ids.len()
                                )),
                        )
                        .child(
                            div()
                                .max_h(px(360.))
                                .overflow_hidden()
                                .child(members),
                        ),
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
                                .id("group-create-cancel")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.close_group_create(cx);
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
                                .bg(rgb(palette::accent()))
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::WHITE))
                                .id("group-create-submit")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.create_group_dm(cx);
                                }))
                                .child(crate::i18n::t("创建")),
                        ),
                ),
        )
        .into_any_element()
}
