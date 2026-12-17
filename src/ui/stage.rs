//! Stage 频道：主题、发言者、听众与上麦申请。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::theme::palette;
use crate::ui::{avatar, ico};

use gpui_kit::assets::IconName;
use gpui_kit::component::{h_flex, v_flex, Size};
use gpui_kit::prelude::FluentBuilder as _;

fn member_row(
    id: &str,
    name: &str,
    color: u32,
    role: &str,
    index: usize,
    app: &DiscordApp,
    cx: &mut Context<DiscordApp>,
) -> AnyElement {
    let user_id = id.to_string();
    let can_promote = app
        .stage_data
        .as_ref()
        .is_some_and(|stage| stage.started_by == app.remote.me_id);
    let is_me = app.remote.me_id == id;
    let allow_id = user_id.clone();
    let reject_id = user_id.clone();
    let demote_id = user_id.clone();
    h_flex()
        .h(px(36.))
        .gap_2()
        .items_center()
        .px_2()
        .rounded(px(6.))
        .bg(rgb(palette::bg_sidebar()))
        .child(avatar(name.chars().next().unwrap_or('?'), color, px(28.), true))
        .child(
            div()
                .flex_1()
                .truncate()
                .text_size(px(12.))
                .text_color(rgb(palette::text_primary()))
                .child(name.to_string()),
        )
        .when(role == "requested" && can_promote, |el| {
            el.child(
                h_flex()
                    .gap_1()
                    .child(
                        div()
                            .px_2()
                            .h(px(24.))
                            .flex()
                            .items_center()
                            .rounded(px(4.))
                            .bg(rgb(palette::accent()))
                            .text_size(px(10.))
                            .text_color(rgb(palette::WHITE))
                            .id(format!("stage-promote-{index}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.promote_stage_member(allow_id.clone(), "speaker", cx);
                            }))
                            .child(crate::i18n::t("允许发言")),
                    )
                    .child(
                        div()
                            .px_2()
                            .h(px(24.))
                            .flex()
                            .items_center()
                            .rounded(px(4.))
                            .bg(rgb(palette::bg_rail()))
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_secondary()))
                            .id(format!("stage-reject-{index}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.promote_stage_member(reject_id.clone(), "audience", cx);
                            }))
                            .child(crate::i18n::t("拒绝")),
                    ),
            )
        })
        .when(role == "speaker" && can_promote && !is_me, |el| {
            el.child(
                div()
                    .px_2()
                    .h(px(24.))
                    .flex()
                    .items_center()
                    .rounded(px(4.))
                    .bg(rgb(palette::bg_rail()))
                    .text_size(px(10.))
                    .text_color(rgb(palette::text_secondary()))
                    .id(format!("stage-demote-{index}"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.promote_stage_member(demote_id.clone(), "audience", cx);
                    }))
                    .child(crate::i18n::t("降为听众")),
            )
        })
        .into_any_element()
}

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    let channel = app.active_channel.clone();
    let me = app.remote.me_id.clone();
    let stage = app.stage_data.clone();
    let mut page = v_flex()
        .w_full()
        .h_full()
        .p_6()
        .gap_4()
        .bg(rgb(palette::bg_chat()))
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(ico(IconName::Radio, Size::Small).text_color(rgb(palette::accent())))
                .child(
                    div()
                        .text_size(px(20.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(channel),
                ),
        );

    let Some(stage) = stage else {
        page = page
            .child(
                v_flex()
                    .gap_2()
                    .p_6()
                    .rounded(px(10.))
                    .bg(rgb(palette::bg_sidebar()))
                    .child(
                        div()
                            .text_size(px(14.))
                            .text_color(rgb(palette::text_secondary()))
                            .child(crate::i18n::t("这个 Stage 还没有开始活动")),
                    )
                    .child(
                        div()
                            .h(px(32.))
                            .w(px(120.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(5.))
                            .bg(rgb(palette::accent()))
                            .text_size(px(12.))
                            .text_color(rgb(palette::WHITE))
                            .id("stage-start")
                            .on_click(cx.listener(|this, _, _, cx| this.start_stage(cx)))
                            .child(crate::i18n::t("开始 Stage")),
                    ),
            );
        if let Some(notice) = &app.stage_notice {
            page = page.child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_dim()))
                    .child(notice.clone()),
            );
        }
        return page.into_any_element();
    };

    let my_role = stage
        .members
        .iter()
        .find(|member| member.id == me)
        .map(|member| member.role.as_str());

    page = page.child(
        v_flex()
            .gap_2()
            .p_4()
            .rounded(px(10.))
            .bg(rgb(palette::bg_sidebar()))
            .child(
                div()
                    .text_size(px(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(palette::text_primary()))
                    .child(stage.topic.clone()),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_dim()))
                    .child(format!(
                        "{} 位发言者 · {} 位听众",
                        stage.speakers.len(),
                        stage.audience.len()
                    )),
            )
            .child(
                h_flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        div()
                            .px_3()
                            .h(px(28.))
                            .flex()
                            .items_center()
                            .rounded(px(4.))
                            .bg(rgb(palette::bg_rail()))
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_primary()))
                            .id("stage-join")
                            .on_click(cx.listener(|this, _, _, cx| this.join_stage(cx)))
                            .child(if my_role.is_some() { "已在 Stage" } else { "加入听众" }),
                    )
                    .when(my_role == Some("speaker"), |el| {
                        el.child(
                            div()
                                .px_3()
                                .h(px(28.))
                                .flex()
                                .items_center()
                                .rounded(px(4.))
                                .bg(rgb(if app.voice_mic_enabled() {
                                    palette::success()
                                } else {
                                    palette::bg_rail()
                                }))
                                .text_size(px(11.))
                                .text_color(rgb(if app.voice_mic_enabled() {
                                    palette::WHITE
                                } else {
                                    palette::text_secondary()
                                }))
                                .id("stage-mic")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_mic(cx);
                                }))
                                .child(if app.voice_mic_enabled() {
                                    "麦克风已开"
                                } else {
                                    "打开麦克风"
                                }),
                        )
                    })
                    .when(my_role != Some("speaker"), |el| {
                        el.child(
                            div()
                                .px_3()
                                .h(px(28.))
                                .flex()
                                .items_center()
                                .rounded(px(4.))
                                .bg(rgb(palette::accent()))
                                .text_size(px(11.))
                                .text_color(rgb(palette::WHITE))
                                .id("stage-request")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.request_stage_speak(cx)
                                }))
                                .child(if my_role == Some("requested") {
                                    "等待主持人"
                                } else {
                                    "申请发言"
                                }),
                        )
                    })
                    .when(my_role.is_some(), |el| {
                        el.child(
                            div()
                                .px_3()
                                .h(px(28.))
                                .flex()
                                .items_center()
                                .rounded(px(4.))
                                .bg(rgb(palette::bg_rail()))
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_secondary()))
                                .id("stage-leave")
                                .on_click(cx.listener(|this, _, _, cx| this.leave_stage(cx)))
                                .child(crate::i18n::t("离开 Stage")),
                        )
                    })
                    .child(
                        div()
                            .px_3()
                            .h(px(28.))
                            .flex()
                            .items_center()
                            .rounded(px(4.))
                            .bg(rgb(palette::danger()))
                            .text_size(px(11.))
                            .text_color(rgb(palette::WHITE))
                            .id("stage-end")
                            .on_click(cx.listener(|this, _, _, cx| this.end_stage(cx)))
                            .child(crate::i18n::t("结束")),
                    ),
            ),
    );

    let mut speakers = v_flex().gap_1();
    for (index, row) in stage.speakers.iter().enumerate() {
        speakers = speakers.child(member_row(
            &row.id, &row.name, row.color, "speaker", index, app, cx,
        ));
    }
    page = page.child(
        v_flex()
            .gap_2()
            .child(
                div()
                    .text_size(px(11.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(palette::text_muted()))
                    .child(crate::i18n::t("发言者")),
            )
            .child(speakers),
    );

    if !stage.requests.is_empty() {
        let mut requests = v_flex().gap_1();
        for (index, row) in stage.requests.iter().enumerate() {
            requests = requests.child(member_row(
                &row.id,
                &row.name,
                row.color,
                "requested",
                index + 100,
                app,
                cx,
            ));
        }
        page = page.child(
            v_flex()
                .gap_2()
                .child(
                    div()
                        .text_size(px(11.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(palette::text_muted()))
                        .child(crate::i18n::t("上麦申请")),
                )
                .child(requests),
        );
    }

    let mut audience = h_flex().flex_wrap().gap_2();
    let can_promote = stage.started_by == me;
    for (index, row) in stage.audience.iter().enumerate() {
        let row_id = row.id.clone();
        let can_invite = can_promote && row.id != me;
        audience = audience.child(
            h_flex()
                .gap_1()
                .items_center()
                .px_2()
                .h(px(24.))
                .rounded(px(4.))
                .bg(rgb(palette::bg_rail()))
                .child(avatar(
                    row.name.chars().next().unwrap_or('?'),
                    row.color,
                    px(18.),
                    false,
                ))
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(row.name.clone()),
                )
                .when(can_invite, |el| {
                    el.child(
                        div()
                            .px_1()
                            .h(px(18.))
                            .flex()
                            .items_center()
                            .rounded(px(3.))
                            .bg(rgb(palette::accent()))
                            .text_size(px(9.))
                            .text_color(rgb(palette::WHITE))
                            .id(format!("stage-invite-{index}"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.promote_stage_member(row_id.clone(), "speaker", cx);
                            }))
                            .child(crate::i18n::t("邀请发言")),
                    )
                }),
        );
    }
    page = page.child(
        v_flex()
            .gap_2()
            .child(
                div()
                    .text_size(px(11.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(palette::text_muted()))
                    .child(if crate::i18n::is_en() {
                        format!("Audience · {}", stage.audience.len())
                    } else {
                        format!("听众 · {}", stage.audience.len())
                    }),
            )
            .child(audience),
    );

    if let Some(notice) = &app.stage_notice {
        page = page.child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::text_dim()))
                .child(notice.clone()),
        );
    }
    page.into_any_element()
}
