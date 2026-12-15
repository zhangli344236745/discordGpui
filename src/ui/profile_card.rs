use gpui_kit::*;

use crate::app::{CallMode, DiscordApp};
use crate::ui::theme::palette;
use crate::ui::{avatar, filter_chip, ico, icon_button};

use gpui_kit::assets::IconName;
use gpui_kit::component::{h_flex, v_flex, Size};
use gpui_kit::prelude::FluentBuilder as _;

/// 用户资料卡弹层：点击消息作者或成员弹出，展示身份信息并提供私信入口。
/// 绝对定位，由 app 顶层 Render 挂到相对定位的根容器上。
pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let target = match app.profile_target {
        Some(name) => name,
        None => return div(),
    };
    let info = app.profile_info(target);
    let call_target = info.name;
    let is_friend = app.friends.iter().any(|friend| friend.name == info.name);
    let target_note = info
        .user_id
        .as_ref()
        .and_then(|user_id| app.friend_notes.get(user_id))
        .cloned()
        .unwrap_or_default();
    let call_mode = app
        .dm_call
        .as_ref()
        .filter(|call| call.friend == call_target)
        .map(|call| call.mode);

    div()
        .absolute()
        .left(px(120.))
        .top(px(120.))
        .w(px(300.))
        .rounded(px(8.))
        .bg(rgb(palette::bg_footer()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .shadow_lg()
        .overflow_hidden()
        // 顶部横幅
        .child(
            div()
                .h(px(60.))
                .w_full()
                .bg(rgb(info.color)),
        )
        .child(
            v_flex()
                .p_4()
                .gap_3()
                .child(
                    h_flex().relative().mt(px(-30.)).child(avatar(
                        info.name.chars().next().unwrap_or('?'),
                        info.color,
                        px(64.),
                        info.online,
                    )),
                )
                .child(
                    v_flex().gap_1().child(
                        div()
                            .text_size(px(20.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(palette::text_primary()))
                            .child(info.name),
                    )
                    .child(
                        h_flex()
                            .flex_wrap()
                            .gap_2()
                            .items_center()
                            .child(
                                h_flex()
                                    .flex_wrap()
                                    .gap_1()
                                    .children(info.roles.iter().map(|role| {
                                        let color = app.role_color(role);
                                        let role_name = (*role).to_string();
                                        let icon = app
                                            .roles
                                            .iter()
                                            .find(|item| item.name == *role)
                                            .map(|item| item.icon.as_str())
                                            .unwrap_or("");
                                        div()
                                            .px_2()
                                            .py(px(2.))
                                            .rounded(px(4.))
                                            .bg(rgb(palette::bg_channel_selected()))
                                            .text_size(px(11.))
                                            .text_color(rgb(color))
                                            .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                                            .id(format!("profile-role-{role}"))
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.filter_members_by_role(
                                                    role_name.clone(),
                                                    window,
                                                    cx,
                                                );
                                            }))
                                            .child(if icon.is_empty() {
                                                (*role).to_string()
                                            } else {
                                                format!("{icon} {role}")
                                            })
                                    })),
                            )
                        .child(
                            h_flex()
                                .gap_1()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_muted()))
                                .child(
                                    div()
                                        .w(px(7.))
                                        .h(px(7.))
                                        .rounded_full()
                                        .bg(rgb(if info.online {
                                            palette::online()
                                        } else {
                                            palette::text_dim()
                                        })),
                                )
                                .child(if info.online { "在线" } else { "离线" }),
                        ),
                    ),
                )
                .child(
                    div()
                        .p_3()
                        .rounded(px(6.))
                        .bg(rgb(palette::bg_rail()))
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(info.activity),
                )
                .when(is_friend && info.user_id.is_some(), |el| {
                    let user_id = info.user_id.clone().unwrap_or_default();
                    let target_name = info.name.to_string();
                    let note = target_note.clone();
                    let note_empty = note.is_empty();
                    el.child(
                        v_flex()
                            .w_full()
                            .gap_1()
                            .p_3()
                            .rounded(px(6.))
                            .bg(rgb(palette::bg_rail()))
                            .child(
                                h_flex()
                                    .w_full()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(rgb(palette::text_dim()))
                                            .child(crate::i18n::t("备注")),
                                    )
                                    .child(filter_chip(
                                        if note_empty {
                                            crate::i18n::t("添加备注")
                                        } else {
                                            crate::i18n::t("编辑备注")
                                        },
                                        false,
                                        "profile-edit-note",
                                        Box::new(move |this, window, cx| {
                                            this.open_friend_note(
                                                user_id.clone(),
                                                target_name.clone(),
                                                window,
                                                cx,
                                            )
                                        }),
                                        cx,
                                    )),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(if note_empty {
                                        palette::text_dim()
                                    } else {
                                        palette::text_secondary()
                                    }))
                                    .child(if note_empty {
                                        crate::i18n::t("仅自己可见").to_string()
                                    } else {
                                        note
                                    }),
                            )
                            .when(app.friend_note_notice.is_some(), |el| {
                                el.child(
                                    div()
                                        .text_size(px(11.))
                                        .text_color(rgb(palette::danger()))
                                        .child(
                                            app.friend_note_notice.clone().unwrap_or_default(),
                                        ),
                                )
                            }),
                    )
                })
                .when(
                    app.profile_mutual_loaded
                        && (!app.profile_mutual_servers.is_empty()
                            || !app.profile_mutual_friends.is_empty()
                            || app.profile_mutual_dms > 0),
                    |el| {
                        let mut panel = v_flex()
                            .w_full()
                            .gap_1()
                            .p_3()
                            .rounded(px(6.))
                            .bg(rgb(palette::bg_rail()))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(palette::text_dim()))
                                    .child(crate::i18n::t("共同关系")),
                            );
                        if !app.profile_mutual_servers.is_empty() {
                            let mut chips = h_flex().flex_wrap().gap_1();
                            for (index, name) in app.profile_mutual_servers.iter().enumerate() {
                                let target = name.clone();
                                chips = chips.child(filter_chip(
                                    name.clone(),
                                    false,
                                    format!("profile-mutual-server-{index}"),
                                    Box::new(move |this, window, cx| {
                                        this.jump_to_mutual_server(target.clone(), window, cx)
                                    }),
                                    cx,
                                ));
                            }
                            panel = panel.child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(rgb(palette::text_dim()))
                                            .child(crate::i18n::t("共同服务器")),
                                    )
                                    .child(chips),
                            );
                        }
                        if !app.profile_mutual_friends.is_empty() {
                            let mut chips = h_flex().flex_wrap().gap_1();
                            for (index, name) in app.profile_mutual_friends.iter().enumerate() {
                                let target = name.clone();
                                chips = chips.child(filter_chip(
                                    name.clone(),
                                    false,
                                    format!("profile-mutual-friend-{index}"),
                                    Box::new(move |this, _, cx| {
                                        this.open_mutual_friend(target.clone(), cx)
                                    }),
                                    cx,
                                ));
                            }
                            panel = panel.child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(rgb(palette::text_dim()))
                                            .child(crate::i18n::t("共同好友")),
                                    )
                                    .child(chips),
                            );
                        }
                        if app.profile_mutual_dms > 0 {
                            panel = panel.child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(palette::text_secondary()))
                                    .child(format!(
                                        "{} · {}",
                                        crate::i18n::t("共同私信"),
                                        app.profile_mutual_dms
                                    )),
                            );
                        }
                        el.child(panel)
                    },
                )
                .when(info.joined.is_some(), |el| {
                    el.child(
                        h_flex()
                            .gap_1()
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_dim()))
                            .child(ico(IconName::CalendarDays, Size::XSmall))
                            .child(info.joined.clone().unwrap_or_default()),
                    )
                })
                .when(info.user_id.is_some(), |el| {
                    let user_id = info.user_id.clone().unwrap_or_default();
                    el.child(
                        h_flex()
                            .gap_1()
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_dim()))
                            .hover(|el| el.text_color(rgb(palette::text_link())))
                            .id("profile-copy-id")
                            .on_click(cx.listener(move |_, _, _, cx| {
                                cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                    user_id.clone(),
                                ));
                            }))
                            .child(ico(IconName::Copy, Size::XSmall))
                            .child(crate::i18n::t("复制 ID")),
                    )
                })
                .child(
                    h_flex()
                        .gap_2()
                        .mt_1()
                        .child(
                            h_flex()
                                .flex_1()
                                .h(px(34.))
                                .items_center()
                                .justify_center()
                                .gap_2()
                                .rounded(px(4.))
                                .bg(rgb(palette::accent()))
                                .text_color(rgb(palette::WHITE))
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .hover(|el| el.bg(rgb(palette::accent_hover())))
                                .child(ico(IconName::MessageSquare, Size::XSmall))
                                .child(crate::i18n::t("发消息"))
                                .id("profile-send-dm")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    if let Some(name) = this.profile_target {
                                        this.open_dm(name.to_string(), window, cx);
                                    }
                                })),
                        )
                        .child(icon_button(
                            IconName::Phone,
                            Size::Small,
                            px(34.),
                            "profile-voice-call",
                            call_mode == Some(CallMode::Voice),
                            Box::new(move |this, _, cx| {
                                this.start_dm_call(call_target.to_string(), CallMode::Voice, cx);
                            }),
                            cx,
                        ))
                        .child(icon_button(
                            IconName::Video,
                            Size::Small,
                            px(34.),
                            "profile-video-call",
                            call_mode == Some(CallMode::Video),
                            Box::new(move |this, _, cx| {
                                this.start_dm_call(call_target.to_string(), CallMode::Video, cx);
                            }),
                            cx,
                        ))
                        .child(
                            div()
                                .w(px(34.))
                                .h(px(34.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(4.))
                                .bg(rgb(palette::bg_channel_hover()))
                                .text_color(rgb(palette::text_secondary()))
                                .hover(|el| el.text_color(rgb(palette::text_primary())))
                                .child(ico(IconName::X, Size::XSmall))
                                .id("profile-close")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.close_profile();
                                    cx.notify();
                                })),
                        ),
                ),
        )
}
