//! 消息提醒浮层：选择提醒时间，查看与取消该消息的待处理提醒。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::theme::palette;
use crate::ui::{close_button, ico};

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

fn remind_label(iso: &str) -> String {
    if iso.len() >= 16 {
        format!("{} {}", &iso[5..10], &iso[11..16])
    } else {
        iso.to_string()
    }
}

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    let Some((_kind, _message_id, title, x, y)) = app.reminder_target.clone() else {
        return div().into_any_element();
    };
    let left = x.min(1080.);
    let top = y.min(480.);

    let presets = [
        ("5 分钟", 5u32),
        ("10 分钟", 10),
        ("1 小时", 60),
        ("2 小时", 120),
        ("明天", 24 * 60),
        ("3 天", 3 * 24 * 60),
    ];
    let mut preset_row = h_flex().gap_2().flex_wrap();
    for (label, minutes) in presets {
        preset_row = preset_row.child(
            div()
                .w(px(96.))
                .h(px(28.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .bg(rgb(palette::bg_rail()))
                .text_size(px(11.))
                .text_color(rgb(palette::text_secondary()))
                .hover(|el| {
                    el.bg(rgb(palette::bg_channel_hover()))
                        .text_color(rgb(palette::text_primary()))
                })
                .id(format!("reminder-preset-{minutes}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.create_reminder(minutes, cx);
                }))
                .child(crate::i18n::t(label)),
        );
    }

    let mut items = v_flex().gap_1();
    if app.reminder_items.is_empty() {
        items = items.child(
            div()
                .py_2()
                .text_size(px(11.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("这条消息还没有待处理提醒")),
        );
    } else {
        for item in &app.reminder_items {
            let id = item.id.clone();
            items = items.child(
                h_flex()
                    .h(px(28.))
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .truncate()
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_secondary()))
                            .child(
                                item.remind_at
                                    .as_deref()
                                    .map(remind_label)
                                    .unwrap_or_else(|| "待提醒".into()),
                            ),
                    )
                    .child(
                        div()
                            .px_1()
                            .text_size(px(10.))
                            .text_color(rgb(palette::danger()))
                            .id(format!("reminder-cancel-{}", item.id))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.cancel_reminder(id.clone(), cx);
                            }))
                            .child(crate::i18n::t("取消")),
                    ),
            );
        }
    }

    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .id("reminder-backdrop")
        .on_click(cx.listener(|this, _, _, cx| this.close_reminder(cx)))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, _, _, cx| this.close_reminder(cx)),
        )
        .child(
            v_flex()
                .absolute()
                .left(px(left))
                .top(px(top))
                .w(px(320.))
                .p_2()
                .gap_2()
                .rounded(px(8.))
                .bg(rgb(palette::bg_footer()))
                .border_1()
                .border_color(rgb(palette::border_default()))
                .shadow_lg()
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(ico(IconName::AlarmClockPlus, Size::XSmall))
                        .child(
                            div()
                                .flex_1()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::text_primary()))
                                .child(crate::i18n::t("消息提醒")),
                        )
                        .child(close_button(
                            "reminder-close",
                            Box::new(|this, _, cx| this.close_reminder(cx)),
                            cx,
                        )),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_dim()))
                        .child(title),
                )
                .child(preset_row)
                .child(
                    h_flex()
                        .gap_2()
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
                                        Input::new(&app.reminder_custom_input),
                                        Size::Small,
                                    )
                                    .w_full(),
                                ),
                        )
                        .child(
                            div()
                                .h(px(28.))
                                .px_3()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(4.))
                                .bg(rgb(palette::accent()))
                                .text_size(px(11.))
                                .text_color(rgb(palette::WHITE))
                                .child(crate::i18n::t("创建"))
                                .id("reminder-custom-create")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.create_custom_reminder(window, cx);
                                })),
                        ),
                )
                .when(app.reminder_notice.is_some(), |el| {
                    el.child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(palette::danger()))
                            .child(app.reminder_notice.clone().unwrap_or_default()),
                    )
                })
                .child(
                    h_flex()
                        .pt_1()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(10.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(palette::text_muted()))
                                .child(crate::i18n::t("待处理提醒")),
                        )
                        .when(!app.reminder_items.is_empty(), |el| {
                            el.child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(palette::danger()))
                                    .hover(|el| el.underline())
                                    .child(crate::i18n::t("全部取消"))
                                    .id("reminder-cancel-all")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.cancel_all_reminders(cx);
                                    })),
                            )
                        }),
                )
                .child(items)
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_dim()))
                        .child(crate::i18n::t("到点后会出现在通知中心")),
                ),
        )
        .into_any_element()
}
