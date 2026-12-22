//! 语音房间面板：连接语音后浮在侧栏底部状态条上方的参与者列表。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::theme::palette;
use crate::ui::{avatar, filter_chip, ico};

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

fn voice_move_choices(app: &DiscordApp) -> Vec<(String, String)> {
    let server_index = app
        .voice_channel
        .as_ref()
        .map(|(index, _)| *index)
        .unwrap_or(app.active_server);
    let current_channel_id = app.voice_channel_id.as_deref().unwrap_or("");
    let Some(server) = app.servers.get(server_index) else {
        return Vec::new();
    };
    let mut choices = Vec::new();
    for category in &server.categories {
        for channel in &category.channels {
            if !matches!(
                channel.kind,
                crate::data::ChannelKind::Voice | crate::data::ChannelKind::Stage
            ) {
                continue;
            }
            let key = format!("{}/{}", server.name, channel.name);
            let Some(id) = app.remote.channels.get(&key) else {
                continue;
            };
            if id != current_channel_id {
                choices.push((id.clone(), channel.name.clone()));
            }
        }
    }
    choices
}

/// 面板标题栏 + 参与者列表 + 本地设备控制。
pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let (server, channel) = match app.voice_label() {
        Some(label) => label,
        None => return div().into_any_element(),
    };
    let move_choices = voice_move_choices(app);
    let invite_query = app.voice_invite_search.read(cx).value().trim().to_string();
    let invite_online_only = app.voice_invite_online_only;
    let mut invite_friends: Vec<(String, bool)> = app
        .friends
        .iter()
        .filter(|friend| {
            crate::app::invite_friend_visible(
                friend.online,
                friend.name,
                &invite_query,
                invite_online_only,
            )
        })
        .map(|friend| (friend.name.to_string(), friend.online))
        .collect();
    invite_friends.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    invite_friends.truncate(8);
    let recent_invites: Vec<String> = app
        .voice_invite_recent
        .iter()
        .filter(|name| {
            !invite_online_only
                || app
                    .friends
                    .iter()
                    .any(|friend| friend.name == name.as_str() && friend.online)
        })
        .cloned()
        .collect();
    let invite_all_count = app
        .friends
        .iter()
        .filter(|friend| {
            friend.online
                && !app.voice_friend_in_channel(friend.name)
                && !app.voice_invite_sent.contains(friend.name)
        })
        .count();
    let voice_channel_status = app.channel_voice_status_of(&channel);
    let screen_count = app
        .voice_participants
        .iter()
        .filter(|participant| participant.screen)
        .count()
        + usize::from(app.voice_screen_on);
    let camera_count = app
        .voice_participants
        .iter()
        .filter(|participant| participant.camera)
        .count()
        + usize::from(app.voice_camera_on);

    // 视频平铺：屏幕共享优先、最近更新在前，最多 9 路；列数按数量自适应。
    let mut panel = v_flex().gap_1();
    let (tiles, remaining) = app.video_tiles(9);
    let columns = crate::app::video_grid_columns(tiles.len());
    let tile_height = crate::app::video_tile_height(columns);
    let focused_tile = app.focused_video_tile();
    let local_camera = app.local_camera_tile();

    if let Some(focused) = focused_tile.clone() {
        let tile_label = format!(
            "{} · {}",
            if focused.local {
                crate::i18n::t("你").to_string()
            } else {
                focused.identity.clone()
            },
            crate::i18n::t(if focused.kind == "screen" { "屏幕" } else { "摄像头" })
        );
        let identity = focused.identity.clone();
        let kind = focused.kind.clone();
        let unfocus_identity = identity.clone();
        let unfocus_kind = kind.clone();
        let pip = local_camera
            .clone()
            .filter(|local| local.identity != identity || local.kind != kind);
        let mut stage = div()
            .relative()
            .h(px(220.))
            .rounded(px(6.))
            .overflow_hidden()
            .child(
                img(ImageSource::Render(focused.frame.clone()))
                    .w_full()
                    .h_full()
                    .object_fit(ObjectFit::Cover),
            )
            .child(
                div()
                    .absolute()
                    .left(px(6.))
                    .bottom(px(6.))
                    .px(px(5.))
                    .py(px(1.))
                    .rounded(px(2.))
                    .bg(rgb(palette::bg_rail()))
                    .text_size(px(10.))
                    .text_color(rgb(palette::text_primary()))
                    .child(tile_label),
            )
            .child(
                h_flex()
                    .absolute()
                    .right(px(6.))
                    .top(px(6.))
                    .gap_1()
                    .child(
                        div()
                            .id("voice-tile-fullscreen")
                            .px(px(6.))
                            .py(px(2.))
                            .rounded(px(3.))
                            .bg(rgb(palette::bg_rail()))
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_primary()))
                            .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                            .child(crate::i18n::t("全屏"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_video_fullscreen(cx);
                            })),
                    )
                    .child(
                        div()
                            .id("voice-tile-unfocus")
                            .px(px(6.))
                            .py(px(2.))
                            .rounded(px(3.))
                            .bg(rgb(palette::bg_rail()))
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_primary()))
                            .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                            .child(crate::i18n::t("还原"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.toggle_video_focus(&unfocus_identity, &unfocus_kind, cx)
                            })),
                    ),
            );
        if let Some(local) = pip {
            let pip_key = (local.identity.clone(), local.kind.clone());
            stage = stage.child(
                div()
                    .id("voice-tile-pip")
                    .absolute()
                    .right(px(6.))
                    .bottom(px(6.))
                    .w(px(92.))
                    .h(px(52.))
                    .rounded(px(4.))
                    .overflow_hidden()
                    .border_1()
                    .border_color(rgb(palette::text_primary()))
                    .child(
                        img(ImageSource::Render(local.frame.clone()))
                            .w_full()
                            .h_full()
                            .object_fit(ObjectFit::Cover),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(4.))
                            .bottom(px(4.))
                            .px(px(3.))
                            .rounded(px(2.))
                            .bg(rgb(palette::bg_rail()))
                            .text_size(px(8.))
                            .text_color(rgb(palette::text_primary()))
                            .child(crate::i18n::t("你")),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.toggle_video_focus(&pip_key.0, &pip_key.1, cx);
                    })),
            );
        }
        panel = panel.child(stage);
    }

    for (index, chunk) in tiles.chunks(columns).enumerate() {
        // 聚焦时下方平铺隐藏，避免重复画面
        if focused_tile.is_some() {
            break;
        }
        let mut row = h_flex().gap_1();
        for (offset, tile) in chunk.iter().enumerate() {
            let identity = tile.identity.clone();
            let kind = tile.kind.clone();
            row = row.child(
                div()
                    .flex_1()
                    .relative()
                    .h(px(tile_height))
                    .rounded(px(4.))
                    .overflow_hidden()
                    .when(tile.speaking, |el| {
                        el.border_2().border_color(rgb(palette::accent()))
                    })
                    .id(format!("voice-tile-{index}-{offset}"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.toggle_video_focus(&identity, &kind, cx)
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
                            .left(px(4.))
                            .bottom(px(4.))
                            .px(px(4.))
                            .py(px(1.))
                            .rounded(px(2.))
                            .bg(rgb(palette::bg_rail()))
                            .text_size(px(9.))
                            .text_color(rgb(palette::text_primary()))
                            .child(format!(
                                "{} · {}",
                                if tile.local {
                                    crate::i18n::t("你").to_string()
                                } else {
                                    tile.identity.clone()
                                },
                                crate::i18n::t(if tile.kind == "screen" {
                                    "屏幕"
                                } else {
                                    "摄像头"
                                })
                            )),
                    ),
            );
        }
        for _ in chunk.len()..columns {
            row = row.child(div().flex_1());
        }
        panel = panel.child(row);
    }
    if remaining > 0 {
        panel = panel.child(
            div()
                .text_size(px(10.))
                .text_color(rgb(palette::text_dim()))
                .child(if crate::i18n::is_en() {
                    format!("{remaining} more video feeds hidden")
                } else {
                    format!("还有 {remaining} 路画面未显示")
                }),
        );
    }

    let mut rows = v_flex().gap_1();
    let participant_query = app.voice_room_search.read(cx).value().trim().to_string();
    let show_self = participant_query.is_empty()
        || crate::app::participant_matches_query("你", &participant_query)
        || crate::app::participant_matches_query(&app.me.display_name, &participant_query);
    rows = rows.child(
        div()
            .w_full()
            .rounded(px(4.))
            .bg(rgb(palette::bg_composer()))
            .border_1()
            .border_color(rgb(palette::border_default()))
            .child(
                <Input as Sizable>::with_size(
                    Input::new(&app.voice_room_search),
                    Size::Small,
                )
                .w_full(),
            ),
    );

    // 自己：状态取自底部用户栏的麦克风开关。
    let self_speaking = app
        .active_speakers
        .iter()
        .any(|name| name == "你" || name == &app.me.display_name);
    let self_row = h_flex()
        .gap_2()
        .px_2()
        .py_1()
        .rounded(px(4.))
        .when(self_speaking, |el| el.bg(rgb(palette::bg_channel_hover())))
        .child(avatar('你', palette::accent(), px(26.), false))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(12.))
                .text_color(rgb(if self_speaking {
                    palette::accent()
                } else {
                    palette::text_primary()
                }))
                .child(crate::i18n::t("你")),
        )
        .child(
            div()
                .text_color(rgb(if app.voice_mic_enabled() {
                    palette::success()
                } else {
                    palette::danger()
                }))
                .child(ico(
                    if app.voice_mic_enabled() {
                        IconName::Mic
                    } else {
                        IconName::MicOff
                    },
                    Size::XSmall,
                )),
        )
        .when(app.voice_deafened(), |el| {
            el.child(
                div()
                    .text_color(rgb(palette::danger()))
                    .child(ico(IconName::HeadphoneOff, Size::XSmall)),
            )
        });
    if show_self {
        rows = rows.child(self_row);
    }
    let mut matched_any = show_self;

    for (index, participant) in app
        .voice_participants
        .iter()
        .enumerate()
        .filter(|(_, participant)| {
            crate::app::participant_matches_query(participant.name, &participant_query)
        })
    {
        matched_any = true;
        let muted = participant.muted;
        let server_muted = participant.server_muted;
        let camera = participant.camera;
        let screen = participant.screen;
        let server_deaf = participant.server_deaf;
        let speaking = app
            .active_speakers
            .iter()
            .any(|name| name == participant.name);
        let can_mute = !participant.user_id.is_empty() && app.voice_can_mute;
        let can_deafen = !participant.user_id.is_empty() && app.voice_can_deafen;
        let can_remove = !participant.user_id.is_empty() && app.voice_can_moderate;
        let can_move = !participant.user_id.is_empty() && app.voice_can_move;
        let local_muted = app.voice_local_muted.contains(participant.name);
        let mute_name = participant.name.to_string();
        rows = rows.child(
            h_flex()
                .gap_2()
                .px_2()
                .py_1()
                .rounded(px(4.))
                .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                .when(speaking, |el| el.bg(rgb(palette::bg_channel_hover())))
                .child(avatar(
                    participant.name.chars().next().unwrap_or('?'),
                    participant.color,
                    px(26.),
                    true,
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(px(12.))
                        .text_color(rgb(if speaking {
                            palette::accent()
                        } else {
                            palette::text_secondary()
                        }))
                        .child(participant.name),
                )
                .when(participant.deaf, |el| {
                    el.child(
                        div()
                            .w(px(20.))
                            .h(px(20.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(rgb(palette::danger()))
                            .child(ico(IconName::EarOff, Size::XSmall)),
                    )
                })
                .child(
                    div()
                        .w(px(20.))
                        .h(px(20.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(3.))
                        .text_color(rgb(if local_muted {
                            palette::danger()
                        } else {
                            palette::text_dim()
                        }))
                        .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                        .child(ico(IconName::Headphones, Size::XSmall))
                        .id(format!("voice-local-mute-{index}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_voice_local_mute(&mute_name, cx);
                        })),
                )
                .when(can_deafen || server_deaf, |el| {
                    let icon = if server_deaf {
                        IconName::EarOff
                    } else {
                        IconName::Ear
                    };
                    if can_deafen {
                        el.child(
                            div()
                                .w(px(20.))
                                .h(px(20.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(3.))
                                .text_color(rgb(if server_deaf {
                                    palette::danger()
                                } else {
                                    palette::text_dim()
                                }))
                                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                .child(ico(icon, Size::XSmall))
                                .id(format!("voice-server-deafen-{index}"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.toggle_voice_participant_deafen(index, cx);
                                })),
                        )
                    } else {
                        el.child(
                            div()
                                .w(px(20.))
                                .h(px(20.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_color(rgb(palette::danger()))
                                .child(ico(IconName::EarOff, Size::XSmall)),
                        )
                    }
                })
                .when(camera, |el| {
                    let icon = div()
                        .w(px(20.))
                        .h(px(20.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(3.))
                        .text_color(rgb(palette::text_dim()))
                        .child(ico(IconName::Video, Size::XSmall));
                    if can_mute {
                        el.child(
                            icon.id(format!("voice-camera-off-{index}"))
                                .hover(|el| {
                                    el.bg(rgb(palette::danger()))
                                        .text_color(rgb(palette::WHITE))
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.turn_off_voice_camera(index, cx);
                                })),
                        )
                    } else {
                        el.child(icon)
                    }
                })
                .when(screen, |el| {
                    let icon = div()
                        .w(px(20.))
                        .h(px(20.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(3.))
                        .text_color(rgb(palette::accent()))
                        .child(ico(IconName::ScreenShare, Size::XSmall));
                    if can_mute {
                        el.child(
                            icon.id(format!("voice-screen-off-{index}"))
                                .hover(|el| {
                                    el.bg(rgb(palette::danger()))
                                        .text_color(rgb(palette::WHITE))
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.turn_off_voice_screen(index, cx);
                                })),
                        )
                    } else {
                        el.child(icon)
                    }
                })
                .when(can_mute, |el| {
                    el.child(
                        div()
                            .w(px(20.))
                            .h(px(20.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(3.))
                            .text_color(rgb(if muted {
                                palette::danger()
                            } else {
                                palette::text_dim()
                            }))
                            .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                            .child(ico(
                                if muted { IconName::MicOff } else { IconName::Mic },
                                Size::XSmall,
                            ))
                            .id(format!("voice-mute-{index}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.toggle_participant_mute(index, cx);
                            })),
                    )
                })
                .when(can_remove, |el| {
                    el.child(
                        div()
                            .w(px(20.))
                            .h(px(20.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(3.))
                            .text_color(rgb(palette::text_dim()))
                            .hover(|el| {
                                el.bg(rgb(palette::danger()))
                                    .text_color(rgb(palette::WHITE))
                            })
                            .child(ico(IconName::UserX, Size::XSmall))
                            .id(format!("voice-kick-{index}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.remove_voice_participant(index, cx);
                            })),
                    )
                })
                .when(can_move, |el| {
                    el.child(
                        div()
                            .w(px(20.))
                            .h(px(20.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(3.))
                            .text_color(rgb(palette::text_dim()))
                            .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                            .child(ico(IconName::ArrowRightLeft, Size::XSmall))
                            .id(format!("voice-move-{index}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_voice_move(index, cx);
                            })),
                    )
                })
                .when(server_deaf, |el| {
                    el.child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(palette::danger()))
                            .child(crate::i18n::t("服务器 Deafen")),
                    )
                })
                .when(server_muted, |el| {
                    el.child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(palette::danger()))
                            .child(crate::i18n::t("服务器静音")),
                    )
                })
                .when(muted && !server_muted, |el| {
                    el.child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_dim()))
                            .child(crate::i18n::t("已静音")),
                    )
                })
                .when(local_muted, |el| {
                    el.child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(palette::danger()))
                            .child(crate::i18n::t("本地静音")),
                    )
                }),
        );
    }
    if !matched_any {
        rows = rows.child(
            div()
                .px_2()
                .py_2()
                .text_size(px(11.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("没有匹配的参与者")),
        );
    }

    v_flex()
        .absolute()
        // 状态条位于 left 72 / bottom 52，面板贴在它上方。
        .left(px(72.))
        .bottom(px(108.))
        .w(px(300.))
        .p_2()
        .gap_2()
        .rounded(px(10.))
        .bg(rgb(palette::bg_footer()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .shadow_lg()
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(ico(IconName::Volume2, Size::Small).text_color(rgb(palette::success())))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(1.))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(12.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::text_primary()))
                                .child(channel),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_dim()))
                                .child(if voice_channel_status.is_empty() {
                                    server
                                } else {
                                    format!("{server} · {voice_channel_status}")
                                }),
                        ),
                )
                .child(
                    div()
                        .w(px(20.))
                        .h(px(20.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(3.))
                        .text_color(rgb(palette::text_secondary()))
                        .hover(|el| {
                            el.bg(rgb(palette::bg_toolbar_hover()))
                                .text_color(rgb(palette::text_primary()))
                        })
                        .child(ico(IconName::X, Size::XSmall))
                        .id("voice-room-close")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.close_voice_room(cx);
                        })),
                ),
        )
        .when(app.voice_stats.is_some(), |el| {
            let stats = app.voice_stats.unwrap_or_default();
            el.child(
                h_flex()
                    .px_2()
                    .gap_2()
                    .items_center()
                    .text_size(px(10.))
                    .text_color(rgb(palette::text_dim()))
                    .child(ico(IconName::Signal, Size::XSmall))
                    .child(format!("{} ms", stats.rtt_ms))
                    .child(if crate::i18n::is_en() {
                        format!("Loss {:.1}%", stats.loss_pct)
                    } else {
                        format!("丢包 {:.1}%", stats.loss_pct)
                    })
                    .child(if crate::i18n::is_en() {
                        format!("Jitter {} ms", stats.jitter_ms)
                    } else {
                        format!("抖动 {} ms", stats.jitter_ms)
                    })
                    .child(format!("↑{}k ↓{}k", stats.up_kbps, stats.down_kbps)),
            )
        })
        .child(
            div()
                .px_2()
                .text_size(px(10.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(palette::text_muted()))
                .child(if crate::i18n::is_en() {
                    format!("Voice room · {} people", app.voice_participants.len() + 1)
                } else {
                    format!("语音房间 · {} 人", app.voice_participants.len() + 1)
                }),
        )
        .when(screen_count > 0 || camera_count > 0, |el| {
            el.child(
                h_flex()
                    .px_2()
                    .gap_2()
                    .items_center()
                    .text_size(px(10.))
                    .text_color(rgb(palette::text_dim()))
                    .when(screen_count > 0, |el| {
                        el.child(
                            h_flex()
                                .gap_1()
                                .items_center()
                                .child(ico(IconName::ScreenShare, Size::XSmall))
                                .child(if crate::i18n::is_en() {
                                format!("Shared {screen_count}")
                            } else {
                                format!("共享 {screen_count}")
                            }),
                        )
                    })
                    .when(camera_count > 0, |el| {
                        el.child(
                            h_flex()
                                .gap_1()
                                .items_center()
                                .child(ico(IconName::Video, Size::XSmall))
                                .child(if crate::i18n::is_en() {
                                format!("Cameras {camera_count}")
                            } else {
                                format!("摄像头 {camera_count}")
                            }),
                        )
                    }),
            )
        })
        .when(app.soundboard_open && app.voice_can_soundboard, |el| {
            let soundboard_query = app.soundboard_search.read(cx).value().trim().to_string();
            let favorites_only = app.soundboard_favorites_only;
            let has_any_favorite = app
                .soundboard_sounds
                .iter()
                .any(|sound| app.soundboard_favorites.contains(&sound.id));
            let soundboard_has_match = app.soundboard_sounds.iter().any(|sound| {
                crate::app::soundboard_sound_matches(&sound.name, &soundboard_query)
                    && (!favorites_only || app.soundboard_favorites.contains(&sound.id))
            });
            let favorite_items: Vec<(usize, String, String)> = app
                .soundboard_sounds
                .iter()
                .enumerate()
                .filter(|(_, sound)| {
                    app.soundboard_favorites.contains(&sound.id)
                        && crate::app::soundboard_sound_matches(
                            &sound.name,
                            &soundboard_query,
                        )
                })
                .map(|(index, sound)| (index, sound.id.clone(), sound.name.clone()))
                .collect();
            let recent_items: Vec<(usize, String, String)> = app
                .soundboard_recent
                .iter()
                .filter_map(|id| {
                    app.soundboard_sounds
                        .iter()
                        .position(|sound| &sound.id == id)
                })
                .filter_map(|index| {
                    let sound = &app.soundboard_sounds[index];
                    (crate::app::soundboard_sound_matches(&sound.name, &soundboard_query)
                        && (!favorites_only
                            || app.soundboard_favorites.contains(&sound.id)))
                    .then(|| (index, sound.id.clone(), sound.name.clone()))
                })
                .collect();
            let mut grid = h_flex().flex_wrap().gap_1();
            for (index, sound) in app
                .soundboard_sounds
                .iter()
                .enumerate()
                .filter(|(_, sound)| {
                    crate::app::soundboard_sound_matches(&sound.name, &soundboard_query)
                        && (!favorites_only || app.soundboard_favorites.contains(&sound.id))
                })
            {
                let sound_id = sound.id.clone();
                let favorite = app.soundboard_favorites.contains(&sound.id);
                grid = grid.child(
                    h_flex()
                        .gap_0p5()
                        .items_center()
                        .child(
                            div()
                                .px_2()
                                .py_1()
                                .rounded(px(4.))
                                .bg(rgb(palette::bg_rail()))
                                .text_size(px(10.5))
                                .text_color(rgb(palette::text_secondary()))
                                .hover(|el| {
                                    el.bg(rgb(palette::bg_channel_hover()))
                                        .text_color(rgb(palette::text_primary()))
                                })
                                .id(format!("voice-soundboard-{index}"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.play_soundboard(index, cx);
                                }))
                                .child(format!("♪ {}", sound.name)),
                        )
                        .child(
                            div()
                                .w(px(20.))
                                .h(px(24.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(4.))
                                .text_size(px(11.))
                                .text_color(rgb(if favorite {
                                    palette::accent()
                                } else {
                                    palette::text_dim()
                                }))
                                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                .child(if favorite { "★" } else { "☆" })
                                .id(format!("voice-soundboard-fav-{index}"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.toggle_soundboard_favorite(sound_id.clone(), cx);
                                })),
                        ),
                );
            }
            if app.soundboard_sounds.is_empty() {
                grid = grid.child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_dim()))
                        .child(crate::i18n::t("暂无音效，可在服务器设置 → 音板上传")),
                );
            } else if favorites_only && !has_any_favorite {
                grid = grid.child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_dim()))
                        .child(crate::i18n::t("暂无收藏音效，点击 ☆ 收藏")),
                );
            } else if !soundboard_has_match {
                grid = grid.child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_dim()))
                        .child(crate::i18n::t("没有匹配的音效")),
                );
            }
            el.child(
                v_flex()
                    .gap_1()
                    .p_1()
                    .rounded(px(4.))
                    .bg(rgb(palette::bg_sidebar()))
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(palette::text_muted()))
                                    .child(crate::i18n::t("音板")),
                            )
                            .child(
                                h_flex()
                                    .items_center()
                                    .gap_1()
                                    .child(filter_chip(
                                        "−",
                                        false,
                                        "voice-soundboard-volume-dec",
                                        Box::new(|this, _, cx| {
                                            this.adjust_soundboard_volume(-5);
                                            cx.notify();
                                        }),
                                        cx,
                                    ))
                                    .child(
                                        div()
                                            .text_size(px(9.5))
                                            .text_color(rgb(palette::text_dim()))
                                            .child(format!("{}%", app.soundboard_volume)),
                                    )
                                    .child(filter_chip(
                                        "+",
                                        false,
                                        "voice-soundboard-volume-inc",
                                        Box::new(|this, _, cx| {
                                            this.adjust_soundboard_volume(5);
                                            cx.notify();
                                        }),
                                        cx,
                                    ))
                                    .child(filter_chip(
                                        crate::i18n::t(if app.soundboard_muted {
                                            "取消静音"
                                        } else {
                                            "静音"
                                        }),
                                        app.soundboard_muted,
                                        "voice-soundboard-mute",
                                        Box::new(|this, _, cx| {
                                            this.toggle_soundboard_muted(cx);
                                        }),
                                        cx,
                                    )),
                            ),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .gap_1()
                            .items_center()
                            .child(
                                div()
                                    .flex_1()
                                    .rounded(px(4.))
                                    .bg(rgb(palette::bg_composer()))
                                    .border_1()
                                    .border_color(rgb(palette::border_default()))
                                    .child(
                                        <Input as Sizable>::with_size(
                                            Input::new(&app.soundboard_search),
                                            Size::Small,
                                        )
                                        .w_full(),
                                    ),
                            )
                            .child(filter_chip(
                                crate::i18n::t("仅看收藏"),
                                app.soundboard_favorites_only,
                                "voice-soundboard-favorites-only",
                                Box::new(|this, _, cx| {
                                    this.toggle_soundboard_favorites_only(cx);
                                }),
                                cx,
                            )),
                    )
                    .when(!favorites_only && !favorite_items.is_empty(), |el| {
                        let mut row = h_flex().flex_wrap().gap_1();
                        for (index, sound_id, name) in favorite_items {
                            let remove_id = sound_id.clone();
                            row = row.child(
                                h_flex()
                                    .items_center()
                                    .rounded(px(4.))
                                    .bg(rgb(palette::bg_rail()))
                                    .text_size(px(10.))
                                    .text_color(rgb(palette::text_secondary()))
                                    .child(
                                        div()
                                            .px_2()
                                            .py_1()
                                            .hover(|el| {
                                                el.bg(rgb(palette::bg_channel_hover()))
                                                    .text_color(rgb(palette::text_primary()))
                                            })
                                            .child(format!("★ {name}"))
                                            .id(format!("voice-soundboard-favorite-{index}"))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.play_soundboard(index, cx);
                                            })),
                                    )
                                    .child(
                                        div()
                                            .px_1()
                                            .py_1()
                                            .text_color(rgb(palette::text_dim()))
                                            .hover(|el| {
                                                el.text_color(rgb(palette::danger()))
                                            })
                                            .child("×")
                                            .id(format!("voice-soundboard-favorite-remove-{index}"))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.remove_soundboard_favorite(
                                                    remove_id.clone(),
                                                    cx,
                                                );
                                            })),
                                    ),
                            );
                        }
                        el.child(
                            h_flex()
                                .w_full()
                                .gap_1()
                                .items_start()
                                .child(
                                    div()
                                        .text_size(px(9.5))
                                        .text_color(rgb(palette::text_dim()))
                                        .child(crate::i18n::t("收藏")),
                                )
                                .child(row)
                                .child(
                                    div()
                                        .text_size(px(9.))
                                        .text_color(rgb(palette::text_dim()))
                                        .hover(|el| {
                                            el.text_color(rgb(palette::text_primary()))
                                        })
                                        .child(crate::i18n::t("清空收藏"))
                                        .id("voice-soundboard-favorites-clear")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.clear_soundboard_favorites(cx);
                                        })),
                                ),
                        )
                    })
                    .when(!recent_items.is_empty(), |el| {
                        let mut row = h_flex().flex_wrap().gap_1();
                        for (index, sound_id, name) in recent_items {
                            let remove_id = sound_id.clone();
                            row = row.child(
                                h_flex()
                                    .items_center()
                                    .rounded(px(4.))
                                    .bg(rgb(palette::bg_rail()))
                                    .text_size(px(10.))
                                    .text_color(rgb(palette::text_secondary()))
                                    .child(
                                        div()
                                            .px_2()
                                            .py_1()
                                            .hover(|el| {
                                                el.bg(rgb(palette::bg_channel_hover()))
                                                    .text_color(rgb(palette::text_primary()))
                                            })
                                            .child(format!("♪ {name}"))
                                            .id(format!("voice-soundboard-recent-{index}"))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.play_soundboard(index, cx);
                                            })),
                                    )
                                    .child(
                                        div()
                                            .px_1()
                                            .py_1()
                                            .text_color(rgb(palette::text_dim()))
                                            .hover(|el| {
                                                el.text_color(rgb(palette::danger()))
                                            })
                                            .child("×")
                                            .id(format!("voice-soundboard-recent-remove-{index}"))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.remove_recent_sound(remove_id.clone(), cx);
                                            })),
                                    ),
                            );
                        }
                        el.child(
                            h_flex()
                                .w_full()
                                .gap_1()
                                .items_start()
                                .child(
                                    div()
                                        .text_size(px(9.5))
                                        .text_color(rgb(palette::text_dim()))
                                        .child(crate::i18n::t("最近播放")),
                                )
                                .child(row)
                                .child(
                                    div()
                                        .text_size(px(9.))
                                        .text_color(rgb(palette::text_dim()))
                                        .hover(|el| {
                                            el.text_color(rgb(palette::text_primary()))
                                        })
                                        .child(crate::i18n::t("清空"))
                                        .id("voice-soundboard-recent-clear")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.clear_soundboard_recent(cx);
                                        })),
                                ),
                        )
                    })
                    .child(grid)
                    .when(app.soundboard_notice.is_some(), |el| {
                        el.child(
                            div()
                                .text_size(px(9.5))
                                .text_color(rgb(palette::text_dim()))
                                .child(app.soundboard_notice.clone().unwrap_or_default()),
                        )
                    }),
            )
        })
        .when(app.voice_invite_open, |el| {
            let mut list = v_flex().w_full().gap_1();
            if invite_friends.is_empty() {
                list = list.child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_dim()))
                        .child(crate::i18n::t(if !invite_query.is_empty() {
                            "没有匹配的好友"
                        } else if invite_online_only {
                            "暂无在线好友"
                        } else {
                            "暂无好友可邀请"
                        })),
                );
            }
            for (index, (name, online)) in invite_friends.iter().enumerate() {
                let target = name.clone();
                let sending = app.voice_invite_sending.as_deref() == Some(name.as_str());
                let in_channel = app.voice_friend_in_channel(name);
                let invited = app.voice_invite_sent.contains(name);
                list = list.child(
                    h_flex()
                        .w_full()
                        .px_2()
                        .py_1()
                        .gap_2()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_sidebar()))
                        .when(!in_channel, |el| {
                            el.hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                        })
                        .when(in_channel, |el| el.opacity(0.6))
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_primary()))
                        .child(
                            div()
                                .w(px(6.))
                                .h(px(6.))
                                .rounded_full()
                                .bg(rgb(if *online {
                                    palette::success()
                                } else {
                                    palette::text_dim()
                                })),
                        )
                        .child(div().flex_1().child(name.clone()))
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(if sending || in_channel {
                                    palette::text_dim()
                                } else if invited {
                                    palette::success()
                                } else {
                                    palette::accent()
                                }))
                                .child(crate::i18n::t(
                                    crate::app::voice_invite_action_label(
                                        in_channel, sending, invited,
                                    ),
                                )),
                        )
                        .id(format!("voice-invite-friend-{index}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.invite_friend_to_voice(target.clone(), cx);
                        })),
                );
            }
            el.child(
                v_flex()
                    .w_full()
                    .gap_1()
                    .p_2()
                    .rounded(px(6.))
                    .bg(rgb(palette::bg_sidebar()))
                    .border_1()
                    .border_color(rgb(palette::border_default()))
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                h_flex()
                                    .gap_1()
                                    .items_center()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(palette::text_primary()))
                                            .child(crate::i18n::t("邀请好友到语音频道")),
                                    )
                                    .when(!app.voice_invite_sent.is_empty(), |el| {
                                        el.child(
                                            div()
                                                .text_size(px(9.))
                                                .text_color(rgb(palette::success()))
                                                .child(crate::app::voice_invite_sent_label(
                                                    app.voice_invite_sent.len(),
                                                    crate::i18n::is_en(),
                                                )),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(palette::text_dim()))
                                    .hover(|el| el.text_color(rgb(palette::text_primary())))
                                    .child(crate::i18n::t("关闭"))
                                    .id("voice-invite-close")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.toggle_voice_invite(window, cx);
                                    })),
                            ),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .gap_1()
                            .items_center()
                            .child(
                                div()
                                    .flex_1()
                                    .rounded(px(4.))
                                    .bg(rgb(palette::bg_composer()))
                                    .border_1()
                                    .border_color(rgb(palette::border_default()))
                                    .child(
                                        <Input as Sizable>::with_size(
                                            Input::new(&app.voice_invite_search),
                                            Size::Small,
                                        )
                                        .w_full(),
                                    ),
                            )
                            .child(filter_chip(
                                crate::i18n::t("仅看在线"),
                                app.voice_invite_online_only,
                                "voice-invite-online-only",
                                Box::new(|this, _, cx| {
                                    this.toggle_voice_invite_online_only(cx);
                                }),
                                cx,
                            )),
                    )
                    .child({
                        let batch_sending = app.voice_invite_sending.as_deref()
                            == Some(crate::app::VOICE_INVITE_BATCH_TARGET);
                        div()
                            .w_full()
                            .px_2()
                            .py_1()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(4.))
                            .bg(rgb(
                                if batch_sending || invite_all_count == 0 {
                                    palette::bg_composer()
                                } else {
                                    palette::accent()
                                },
                            ))
                            .text_size(px(10.5))
                            .text_color(rgb(
                                if batch_sending || invite_all_count == 0 {
                                    palette::text_secondary()
                                } else {
                                    palette::WHITE
                                },
                            ))
                            .child(if batch_sending {
                                crate::i18n::t("正在发送邀请…").to_string()
                            } else {
                                format!(
                                    "{} ({})",
                                    crate::i18n::t("邀请全部在线"),
                                    invite_all_count
                                )
                            })
                            .id("voice-invite-all-online")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.invite_all_online_friends(cx);
                            }))
                    })
                    .child(
                        div()
                            .w_full()
                            .rounded(px(4.))
                            .bg(rgb(palette::bg_composer()))
                            .border_1()
                            .border_color(rgb(palette::border_default()))
                            .child(
                                <Input as Sizable>::with_size(
                                    Input::new(&app.voice_invite_note),
                                    Size::Small,
                                )
                                .w_full(),
                            ),
                    )
                    .when(!recent_invites.is_empty(), |el| {
                        let mut chips = h_flex().flex_wrap().gap_1();
                        for (index, name) in recent_invites.iter().take(5).enumerate() {
                            let target = name.clone();
                            let remove_target = name.clone();
                            chips = chips.child(
                                h_flex()
                                    .items_center()
                                    .rounded(px(4.))
                                    .bg(rgb(palette::bg_rail()))
                                    .text_size(px(10.))
                                    .text_color(rgb(palette::text_secondary()))
                                    .child(
                                        div()
                                            .px_2()
                                            .py_0p5()
                                            .hover(|el| {
                                                el.bg(rgb(palette::bg_channel_hover()))
                                                    .text_color(rgb(palette::text_primary()))
                                            })
                                            .child(name.clone())
                                            .id(format!("voice-invite-recent-{index}"))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.invite_friend_to_voice(target.clone(), cx);
                                            })),
                                    )
                                    .child(
                                        div()
                                            .px_1()
                                            .py_0p5()
                                            .text_color(rgb(palette::text_dim()))
                                            .hover(|el| {
                                                el.text_color(rgb(palette::danger()))
                                            })
                                            .child("×")
                                            .id(format!("voice-invite-recent-remove-{index}"))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.remove_recent_invite(
                                                    remove_target.clone(),
                                                    cx,
                                                );
                                            })),
                                    ),
                            );
                        }
                        el.child(
                            h_flex()
                                .w_full()
                                .gap_1()
                                .items_center()
                                .child(
                                    div()
                                        .text_size(px(9.5))
                                        .text_color(rgb(palette::text_dim()))
                                        .child(crate::i18n::t("最近邀请")),
                                )
                                .child(
                                    div()
                                        .text_size(px(9.))
                                        .text_color(rgb(palette::text_dim()))
                                        .hover(|el| {
                                            el.text_color(rgb(palette::text_primary()))
                                        })
                                        .child(crate::i18n::t("清空最近"))
                                        .id("voice-invite-recent-clear")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.clear_recent_invites(cx);
                                        })),
                                )
                                .child(chips),
                        )
                    })
                    .when(app.voice_invite_notice.is_some(), |el| {
                        el.child(
                            div()
                                .text_size(px(9.5))
                                .text_color(rgb(palette::text_dim()))
                                .child(app.voice_invite_notice.clone().unwrap_or_default()),
                        )
                    })
                    .child(list),
            )
        })
        .when(app.voice_move_target.is_some(), |el| {
            let mut list = v_flex().w_full().gap_1();
            if move_choices.is_empty() {
                list = list.child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_dim()))
                        .child(crate::i18n::t("没有其他语音频道")),
                );
            }
            for (choice_index, (channel_id, channel_name)) in move_choices.iter().enumerate() {
                let target_id = channel_id.clone();
                list = list.child(
                    div()
                        .w_full()
                        .px_2()
                        .py_1()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_sidebar()))
                        .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_primary()))
                        .child(channel_name.clone())
                        .id(format!("voice-move-channel-{choice_index}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.move_voice_participant(target_id.clone(), cx);
                        })),
                );
            }
            el.child(
                v_flex()
                    .w_full()
                    .gap_1()
                    .p_2()
                    .rounded(px(6.))
                    .bg(rgb(palette::bg_sidebar()))
                    .border_1()
                    .border_color(rgb(palette::border_default()))
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::text_primary()))
                                    .child(crate::i18n::t("移动到语音频道")),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(palette::text_dim()))
                                    .hover(|el| el.text_color(rgb(palette::text_primary())))
                                    .child(crate::i18n::t("取消"))
                                    .id("voice-move-cancel")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.cancel_voice_move(cx);
                                    })),
                            ),
                    )
                    .child(list),
            )
        })
        .child(panel)
        .child(rows)
        .child(div().h(px(1.)).bg(rgb(palette::bg_divider())))
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .w(px(30.))
                        .h(px(28.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.))
                        .bg(if app.voice_invite_open {
                            rgb(palette::accent())
                        } else {
                            rgb(palette::bg_rail())
                        })
                        .text_color(if app.voice_invite_open {
                            rgb(palette::WHITE)
                        } else {
                            rgb(palette::text_secondary())
                        })
                        .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                        .child(ico(IconName::UserPlus, Size::XSmall))
                        .id("voice-room-invite")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.toggle_voice_invite(window, cx);
                        })),
                )
                .when(app.voice_can_soundboard, |el| {
                    el.child(
                        div()
                            .w(px(30.))
                            .h(px(28.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(4.))
                            .bg(if app.soundboard_open {
                                rgb(palette::accent())
                            } else {
                                rgb(palette::bg_rail())
                            })
                            .text_color(if app.soundboard_open {
                                rgb(palette::WHITE)
                            } else {
                                rgb(palette::text_secondary())
                            })
                            .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                            .child(ico(IconName::Music, Size::XSmall))
                            .id("voice-room-soundboard")
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_soundboard(cx))),
                    )
                })
                .child(
                    h_flex()
                        .flex_1()
                        .h(px(28.))
                        .justify_center()
                        .gap_1()
                        .rounded(px(4.))
                        .bg(if app.voice_mic_enabled() {
                            rgb(palette::bg_rail())
                        } else {
                            rgb(palette::danger())
                        })
                        .text_size(px(11.))
                        .text_color(if app.voice_mic_enabled() {
                            rgb(palette::text_secondary())
                        } else {
                            rgb(palette::WHITE)
                        })
                        .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                        .child(ico(
                            if app.voice_mic_enabled() {
                                IconName::Mic
                            } else {
                                IconName::MicOff
                            },
                            Size::XSmall,
                        ))
                        .child(if app.voice_mic_enabled() {
                            crate::i18n::t("静音")
                        } else {
                            crate::i18n::t("取消静音")
                        })
                        .id("voice-room-mic")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_mic(cx);
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .w(px(30.))
                        .h(px(28.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.))
                        .bg(if !app.voice_deafened() {
                            rgb(palette::bg_rail())
                        } else {
                            rgb(palette::danger())
                        })
                        .text_color(if !app.voice_deafened() {
                            rgb(palette::text_secondary())
                        } else {
                            rgb(palette::WHITE)
                        })
                        .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                        .child(ico(
                            if !app.voice_deafened() {
                                IconName::Headphones
                            } else {
                                IconName::HeadphoneOff
                            },
                            Size::XSmall,
                        ))
                        .id("voice-room-deafen")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_headphones(cx);
                        })),
                )
                .child(
                    div()
                        .w(px(30.))
                        .h(px(28.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.))
                        .bg(if app.voice_camera_on {
                            rgb(palette::accent())
                        } else {
                            rgb(palette::bg_rail())
                        })
                        .text_color(if app.voice_camera_on {
                            rgb(palette::WHITE)
                        } else {
                            rgb(palette::text_secondary())
                        })
                        .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                        .child(ico(
                            if app.voice_camera_on {
                                IconName::Video
                            } else {
                                IconName::VideoOff
                            },
                            Size::XSmall,
                        ))
                        .id("voice-room-camera")
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_voice_camera(cx))),
                )
                .child(
                    div()
                        .w(px(30.))
                        .h(px(28.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.))
                        .bg(if app.voice_screen_on {
                            rgb(palette::accent())
                        } else {
                            rgb(palette::bg_rail())
                        })
                        .text_color(if app.voice_screen_on {
                            rgb(palette::WHITE)
                        } else {
                            rgb(palette::text_secondary())
                        })
                        .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                        .child(ico(IconName::ScreenShare, Size::XSmall))
                        .id("voice-room-screen")
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_voice_screen(cx))),
                )
                .when(app.voice_screen_on, |el| {
                    el.child(
                        div()
                            .w(px(30.))
                            .h(px(28.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(4.))
                            .bg(if app.screen_paused {
                                rgb(palette::accent())
                            } else {
                                rgb(palette::bg_rail())
                            })
                            .text_color(if app.screen_paused {
                                rgb(palette::WHITE)
                            } else {
                                rgb(palette::text_secondary())
                            })
                            .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                            .child(ico(
                                if app.screen_paused {
                                    IconName::MonitorPlay
                                } else {
                                    IconName::MonitorPause
                                },
                                Size::XSmall,
                            ))
                            .id("voice-room-screen-pause")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_screen_pause(cx)
                            })),
                    )
                    .child(
                        div()
                            .w(px(38.))
                            .h(px(28.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(4.))
                            .bg(if app.screen_region.is_some() {
                                rgb(palette::accent())
                            } else {
                                rgb(palette::bg_rail())
                            })
                            .text_size(px(10.))
                            .text_color(if app.screen_region.is_some() {
                                rgb(palette::WHITE)
                            } else {
                                rgb(palette::text_secondary())
                            })
                            .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                            .child(crate::i18n::t("区域"))
                            .id("voice-room-screen-region")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_screen_region_picker(cx)
                            })),
                    )
                })
                .child(
                    h_flex()
                        .flex_1()
                        .h(px(28.))
                        .justify_center()
                        .gap_1()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_rail()))
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_secondary()))
                        .hover(|el| {
                            el.bg(rgb(palette::danger()))
                                .text_color(rgb(palette::WHITE))
                        })
                        .child(ico(IconName::PhoneOff, Size::XSmall))
                        .child(crate::i18n::t("断开"))
                        .id("voice-room-disconnect")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.leave_voice(cx);
                            cx.notify();
                        })),
                ),
        )
        .into_any_element()
}
