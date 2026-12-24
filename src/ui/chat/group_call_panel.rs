//! 群组通话浮窗：参与者画面宫格与麦克风/摄像头/屏幕/离开控制。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::theme::palette;
use crate::ui::{avatar, danger_icon_button, ico, icon_button};

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

fn tile_label(tile: &crate::app::VideoTile) -> String {
    let who = if tile.local {
        crate::i18n::t("你").to_string()
    } else {
        tile.identity.clone()
    };
    if tile.kind == "screen" {
        if crate::i18n::is_en() {
            format!("Screen share · {who}")
        } else {
            format!("屏幕共享 · {who}")
        }
    } else if crate::i18n::is_en() {
        format!("Camera · {who}")
    } else {
        format!("摄像头 · {who}")
    }
}

fn control(
    icon: IconName,
    label: &'static str,
    id: impl Into<ElementId>,
    active: bool,
    danger: bool,
    handler: Box<crate::ui::widgets::ClickHandler>,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    let button = if danger {
        danger_icon_button(icon, Size::Small, px(30.), id, handler, cx)
            .bg(rgb(palette::danger()))
            .text_color(rgb(palette::WHITE))
            .into_any_element()
    } else {
        icon_button(icon, Size::Small, px(30.), id, active, handler, cx).into_any_element()
    };
    v_flex()
        .flex_1()
        .items_center()
        .gap_1()
        .child(button)
        .child(
            div()
                .text_size(px(9.5))
                .text_color(if danger {
                    rgb(palette::danger())
                } else {
                    rgb(palette::text_dim())
                })
                .child(label),
        )
}

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    let Some(call) = app.group_call.clone() else {
        return div().into_any_element();
    };
    let Some(group) = app
        .active_group
        .as_ref()
        .and_then(|id| app.group_dms.iter().find(|group| &group.id == id))
    else {
        return div().into_any_element();
    };
    let can_end = call.started_by == app.remote.me_id || group.owner_id == app.remote.me_id;
    let (tiles, _) = app.video_tiles(16);
    let focus = app.video_focus.clone();
    let focused = focus.as_ref().and_then(|(identity, kind)| {
        tiles
            .iter()
            .find(|tile| &tile.identity == identity && &tile.kind == kind)
            .cloned()
    });
    let per_page = 4usize;
    let total_pages = tiles.len().div_ceil(per_page).max(1);
    let page = app.group_call_page.min(total_pages - 1);
    let page_tiles: Vec<_> = tiles
        .iter()
        .skip(page * per_page)
        .take(per_page)
        .cloned()
        .collect();

    let body: AnyElement = if app.group_call_connected && !tiles.is_empty() {
        if let Some(tile) = focused {
            let key = (tile.identity.clone(), tile.kind.clone());
            div()
                .relative()
                .w_full()
                .h(px(180.))
                .rounded(px(6.))
                .overflow_hidden()
                .id("group-call-focus")
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.toggle_video_focus(&key.0, &key.1, cx);
                }))
                .child(
                    img(ImageSource::Render(tile.frame.clone()))
                        .w_full()
                        .h_full()
                        .object_fit(ObjectFit::Cover),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(6.))
                        .left(px(6.))
                        .px_2()
                        .py_1()
                        .rounded(px(4.))
                        .bg(rgba(0x000000AA))
                        .text_size(px(10.))
                        .text_color(rgb(palette::WHITE))
                        .child(tile_label(&tile)),
                )
                .child(
                    div()
                        .absolute()
                        .bottom(px(6.))
                        .right(px(6.))
                        .px_2()
                        .py_1()
                        .rounded(px(4.))
                        .bg(rgba(0x000000AA))
                        .text_size(px(9.))
                        .text_color(rgb(palette::WHITE))
                        .child(crate::i18n::t("点击还原")),
                )
                .into_any_element()
        } else {
            let mut grid = v_flex().gap_1();
            for row in page_tiles.chunks(2) {
                let mut line = h_flex().gap_1();
                for tile in row {
                    let key = (tile.identity.clone(), tile.kind.clone());
                    let label = tile_label(tile);
                    line = line.child(
                        div()
                            .relative()
                            .w(px(158.))
                            .h(px(92.))
                            .rounded(px(6.))
                            .overflow_hidden()
                            .bg(rgb(palette::bg_rail()))
                            .id(format!("group-call-tile-{}-{}", tile.identity, tile.kind))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.toggle_video_focus(&key.0, &key.1, cx);
                            }))
                            .child(
                                img(ImageSource::Render(tile.frame.clone()))
                                    .w_full()
                                    .h_full()
                                    .object_fit(ObjectFit::Cover),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .bottom(px(4.))
                                    .left(px(4.))
                                    .px_1p5()
                                    .py_0p5()
                                    .rounded(px(3.))
                                    .bg(rgba(0x000000AA))
                                    .text_size(px(9.))
                                    .text_color(rgb(palette::WHITE))
                                    .child(label),
                            ),
                    );
                }
                grid = grid.child(line);
            }
            if total_pages > 1 {
                grid = grid.child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .px_2()
                                .text_size(px(12.))
                                .text_color(rgb(palette::text_secondary()))
                                .id("group-call-page-prev")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.set_group_call_page(page.saturating_sub(1), cx);
                                }))
                                .child(crate::i18n::t("‹ 上一页")),
                        )
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_dim()))
                                .child(format!("{}/{}", page + 1, total_pages)),
                        )
                        .child(
                            div()
                                .px_2()
                                .text_size(px(12.))
                                .text_color(rgb(palette::text_secondary()))
                                .id("group-call-page-next")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.set_group_call_page(
                                        (page + 1).min(total_pages - 1),
                                        cx,
                                    );
                                }))
                                .child(crate::i18n::t("下一页 ›")),
                        ),
                );
            }
            grid.into_any_element()
        }
    } else {
        let mut people = h_flex().flex_wrap().gap_2();
        for member in &call.participants {
            people = people.child(
                v_flex()
                    .w(px(64.))
                    .items_center()
                    .gap_1()
                    .child(avatar(
                        member.name.chars().next().unwrap_or('?'),
                        member.color,
                        px(34.),
                        true,
                    ))
                    .child(
                        div()
                            .truncate()
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_secondary()))
                            .child(member.name.clone()),
                    ),
            );
        }
        people.into_any_element()
    };

    let mut card = v_flex()
        .absolute()
        .right(px(16.))
        .bottom(px(80.))
        .w(px(340.))
        .p_3()
        .gap_2()
        .rounded(px(10.))
        .bg(rgb(palette::bg_sidebar()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .shadow_lg()
        .id("group-call-panel")
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(group.name.clone()),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .id("group-call-history")
                                .px_1()
                                .text_size(px(10.5))
                                .text_color(rgb(palette::accent()))
                                .hover(|el| el.text_color(rgb(palette::text_primary())))
                                .child(crate::i18n::t("记录"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_call_history(cx)
                                })),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(rgb(palette::text_dim()))
                                .child(if crate::i18n::is_en() {
                                    format!(
                                        "{} · {} people",
                                        crate::i18n::t(if call.kind == "video" {
                                            "视频"
                                        } else {
                                            "语音"
                                        }),
                                        call.participants.len()
                                    )
                                } else {
                                    format!(
                                        "{} · {} 人",
                                        if call.kind == "video" { "视频" } else { "语音" },
                                        call.participants.len()
                                    )
                                }),
                        ),
                ),
        )
        .child(body);

    if let Some(tile) = tiles.iter().find(|tile| tile.kind == "screen").cloned() {
        let key = (tile.identity.clone(), tile.kind.clone());
        let focused_share = app
            .video_focus
            .as_ref()
            .is_some_and(|(identity, kind)| identity == &key.0 && kind == &key.1);
        card = card.child(
            h_flex()
                .h(px(24.))
                .gap_2()
                .items_center()
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .text_size(px(10.5))
                        .text_color(rgb(palette::text_secondary()))
                        .child(tile_label(&tile)),
                )
                .child(
                    div()
                        .px_1()
                        .text_size(px(10.))
                        .text_color(rgb(palette::accent()))
                        .id("group-call-focus-share")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_video_focus(&key.0, &key.1, cx);
                        }))
                        .child(crate::i18n::t(if focused_share { "还原" } else { "聚焦" })),
                ),
        );
    }

    if !app.group_call_connected {
        card = card.child(
            h_flex().w_full().justify_center().child(
                div()
                    .h(px(32.))
                    .px_4()
                    .flex()
                    .items_center()
                    .rounded(px(4.))
                    .bg(rgb(palette::success()))
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(palette::WHITE))
                    .id("group-call-panel-join")
                    .on_click(cx.listener(|this, _, _, cx| this.join_group_call(cx)))
                    .child(crate::i18n::t("加入通话")),
            ),
        );
        return card.into_any_element();
    }

    card = card.child(
        h_flex()
            .w_full()
            .gap_1()
            .child(control(
                if app.mic_on { IconName::Mic } else { IconName::MicOff },
                crate::i18n::t("麦克风"),
                "group-call-mic",
                !app.mic_on,
                false,
                Box::new(|this, _, cx| this.toggle_mic(cx)),
                cx,
            ))
            .child(control(
                if !app.voice_deafened() {
                    IconName::Headphones
                } else {
                    IconName::HeadphoneOff
                },
                crate::i18n::t(if !app.voice_deafened() {
                    "关闭耳机"
                } else {
                    "开启耳机"
                }),
                "group-call-deafen",
                app.voice_deafened(),
                false,
                Box::new(|this, _, cx| this.toggle_headphones(cx)),
                cx,
            ))
            .when(call.kind == "video", |el| {
                el.child(control(
                    if app.voice_camera_on {
                        IconName::Video
                    } else {
                        IconName::VideoOff
                    },
                    crate::i18n::t("摄像头"),
                    "group-call-camera",
                    !app.voice_camera_on,
                    false,
                    Box::new(|this, _, cx| this.toggle_group_call_camera(cx)),
                    cx,
                ))
            })
            .child(control(
                IconName::Monitor,
                crate::i18n::t(if app.screen_paused { "停止" } else { "共享" }),
                "group-call-screen",
                app.voice_screen_on,
                false,
                Box::new(|this, _, cx| this.toggle_group_call_screen(cx)),
                cx,
            ))
            .when(app.voice_screen_on, |el| {
                el.child(control(
                    if app.screen_paused {
                        IconName::MonitorPlay
                    } else {
                        IconName::MonitorPause
                    },
                    crate::i18n::t(if app.screen_paused { "恢复" } else { "暂停" }),
                    "group-call-screen-pause",
                    app.screen_paused,
                    false,
                    Box::new(|this, _, cx| this.toggle_screen_pause(cx)),
                    cx,
                ))
            })
            .child(control(
                IconName::PhoneOff,
                crate::i18n::t("离开"),
                "group-call-leave",
                false,
                true,
                Box::new(|this, _, cx| this.leave_group_call(cx)),
                cx,
            ))
            .when(can_end, |el| {
                el.child(control(
                    IconName::X,
                    crate::i18n::t("结束"),
                    "group-call-end",
                    false,
                    true,
                    Box::new(|this, _, cx| this.end_group_call(cx)),
                    cx,
                ))
            }),
    );
    let me_id = app.remote.me_id.clone();
    let participant_query = app
        .group_call_participants_search
        .read(cx)
        .value()
        .trim()
        .to_lowercase();
    let visible_participants: Vec<_> = call
        .participants
        .iter()
        .filter(|participant| {
            crate::app::group_call_participant_matches(&participant.name, &participant_query)
        })
        .collect();
    let no_participant_match =
        !call.participants.is_empty() && visible_participants.is_empty();
    let mut people = v_flex().gap_1();
    if no_participant_match {
        people = people.child(
            div()
                .px_2()
                .py_2()
                .text_size(px(11.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("没有匹配的参与者。")),
        );
    }
    for participant in visible_participants {
        let id = participant.id.clone();
        let muted = participant.muted;
        let mic_on = participant.mic_on && !participant.muted;
        let camera_on = participant.camera_on;
        let screen_on = participant.screen_on;
        let deaf = participant.deaf || (participant.id == me_id && app.voice_deafened());
        let speaking = app
            .active_speakers
            .iter()
            .any(|name| name == &participant.name);
        let mute_id = id.clone();
        let remove_id = id.clone();
        people = people.child(
            h_flex()
                .h(px(28.))
                .gap_2()
                .items_center()
                .rounded(px(3.))
                .when(speaking, |el| el.bg(rgb(palette::bg_channel_hover())))
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .text_size(px(11.5))
                        .text_color(rgb(if speaking {
                            palette::text_primary()
                        } else {
                            palette::text_secondary()
                        }))
                        .child(participant.name.clone()),
                )
                .when(!mic_on, |el| {
                    el.child(
                        div()
                            .text_color(rgb(palette::danger()))
                            .child(ico(IconName::MicOff, Size::XSmall)),
                    )
                })
                .when(deaf, |el| {
                    el.child(
                        div()
                            .text_color(rgb(palette::danger()))
                            .child(ico(IconName::EarOff, Size::XSmall)),
                    )
                })
                .when(camera_on, |el| {
                    el.child(
                        div()
                            .text_color(rgb(palette::text_dim()))
                            .child(ico(IconName::Video, Size::XSmall)),
                    )
                })
                .when(screen_on, |el| {
                    el.child(
                        h_flex()
                            .gap_0p5()
                            .items_center()
                            .text_color(rgb(palette::accent()))
                            .child(ico(IconName::ScreenShare, Size::XSmall))
                            .child(div().text_size(px(9.5)).child(crate::i18n::t("共享中"))),
                    )
                })
                .when(can_end && participant.id != me_id, |el| {
                    el.child(
                        div()
                            .px_1()
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_dim()))
                            .id(format!("group-call-mute-{id}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_group_call_muted(mute_id.clone(), !muted, cx);
                            }))
                            .child(crate::i18n::t(if muted { "取消静音" } else { "静音" })),
                    )
                    .child(
                        div()
                            .px_1()
                            .text_size(px(10.))
                            .text_color(rgb(palette::danger()))
                            .id(format!("group-call-kick-{id}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.remove_group_call_participant(remove_id.clone(), cx);
                            }))
                            .child(crate::i18n::t("移出")),
                    )
                }),
        );
    }
    card = card.child(
        v_flex()
            .gap_1()
            .pt_1()
            .border_t_1()
            .border_color(rgb(palette::border_default()))
            .child(
                div()
                    .text_size(px(10.5))
                    .text_color(rgb(palette::text_dim()))
                    .child(crate::i18n::t("参与者")),
            )
            .child(
                <Input as Sizable>::with_size(
                    Input::new(&app.group_call_participants_search),
                    Size::Small,
                )
                .w_full(),
            )
            .child(people),
    );
    let invites: Vec<_> = call
        .invites
        .iter()
        .filter(|invite| invite.state != "accepted")
        .collect();
    if !invites.is_empty() {
        let mut rows = v_flex().gap_1();
        for invite in invites {
            let pending = invite.state != "declined" && invite.state != "timeout";
            let label = match invite.state.as_str() {
                "declined" => crate::i18n::t("已拒绝"),
                "timeout" => crate::i18n::t("未接听"),
                _ => crate::i18n::t("待响应"),
            };
            rows = rows.child(
                h_flex()
                    .h(px(24.))
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .truncate()
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_secondary()))
                            .child(invite.name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(9.5))
                            .text_color(if pending {
                                rgb(palette::text_dim())
                            } else {
                                rgb(palette::danger())
                            })
                            .child(label),
                    ),
            );
        }
        card = card.child(
            v_flex()
                .gap_1()
                .pt_1()
                .border_t_1()
                .border_color(rgb(palette::border_default()))
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(rgb(palette::text_dim()))
                        .child(crate::i18n::t("邀请")),
                )
                .child(rows),
        );
    }
    card.into_any_element()
}
