//! 群组通话浮窗：参与者画面宫格与麦克风/摄像头/屏幕/离开控制。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::theme::palette;
use crate::ui::{avatar, danger_icon_button, icon_button};

use gpui_kit::assets::IconName;
use gpui_kit::component::{h_flex, v_flex, Size};
use gpui_kit::prelude::FluentBuilder as _;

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
    let (tiles, more) = app.video_tiles(6);

    let body: AnyElement = if app.group_call_connected && !tiles.is_empty() {
        let mut grid = v_flex().gap_1();
        for row in tiles.chunks(2) {
            let mut line = h_flex().gap_1();
            for tile in row {
                line = line.child(
                    div()
                        .w(px(158.))
                        .h(px(92.))
                        .rounded(px(6.))
                        .overflow_hidden()
                        .bg(rgb(palette::bg_rail()))
                        .child(
                            img(ImageSource::Render(tile.frame.clone()))
                                .w_full()
                                .h_full()
                                .object_fit(ObjectFit::Cover),
                        ),
                );
            }
            grid = grid.child(line);
        }
        if more > 0 {
            grid = grid.child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(palette::text_dim()))
                    .child(format!("还有 {more} 路画面")),
            );
        }
        grid.into_any_element()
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
                    div()
                        .text_size(px(10.5))
                        .text_color(rgb(palette::text_dim()))
                        .child(format!(
                            "{} · {} 人",
                            if call.kind == "video" { "视频" } else { "语音" },
                            call.participants.len()
                        )),
                ),
        )
        .child(body);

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
                    .child("加入通话"),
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
                "麦克风",
                "group-call-mic",
                !app.mic_on,
                false,
                Box::new(|this, _, cx| this.toggle_mic(cx)),
                cx,
            ))
            .when(call.kind == "video", |el| {
                el.child(control(
                    if app.voice_camera_on {
                        IconName::Video
                    } else {
                        IconName::VideoOff
                    },
                    "摄像头",
                    "group-call-camera",
                    !app.voice_camera_on,
                    false,
                    Box::new(|this, _, cx| this.toggle_group_call_camera(cx)),
                    cx,
                ))
            })
            .child(control(
                IconName::Monitor,
                "共享",
                "group-call-screen",
                app.voice_screen_on,
                false,
                Box::new(|this, _, cx| this.toggle_group_call_screen(cx)),
                cx,
            ))
            .child(control(
                IconName::PhoneOff,
                "离开",
                "group-call-leave",
                false,
                true,
                Box::new(|this, _, cx| this.leave_group_call(cx)),
                cx,
            ))
            .when(can_end, |el| {
                el.child(control(
                    IconName::X,
                    "结束",
                    "group-call-end",
                    false,
                    true,
                    Box::new(|this, _, cx| this.end_group_call(cx)),
                    cx,
                ))
            }),
    );
    card.into_any_element()
}
