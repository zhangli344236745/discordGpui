//! 服务器设置左侧分类栏：与 mod.rs 的 SECTIONS 共用唯一数据源。

use gpui_kit::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::DiscordApp;
use crate::ui::{filter_chip, ico};
use crate::ui::theme::palette;

use super::SECTIONS;

/// 分类列表；点击只切换右侧内容，不离开设置页。
pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let mut column = v_flex()
        .w(px(220.))
        .flex_shrink_0()
        .h_full()
        .py_4()
        .px_2()
        .gap(px(2.))
        .bg(rgb(palette::bg_sidebar()))
        .child(
            div()
                .px_3()
                .pb_3()
                .text_size(px(11.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(palette::text_muted()))
                .child(crate::i18n::t("服务器设置")),
        );

    column = column.child(
        <Input as Sizable>::with_size(Input::new(&app.server_settings_search), Size::Small)
            .mx_2()
            .mb_2(),
    );

    if !app.server_settings_recent.is_empty() {
        let mut row = h_flex().flex_wrap().gap_1().mx_2().mb_2();
        for (index, section) in app.server_settings_recent.iter().take(4).enumerate() {
            let value = *section;
            row = row.child(filter_chip(
                super::section_title(value),
                app.server_settings_section == value,
                format!("server-settings-recent-{index}"),
                Box::new(move |this, window, cx| {
                    this.select_server_settings_section(value, window, cx)
                }),
                cx,
            ));
        }
        column = column.child(
            div()
                .px_3()
                .pb_1()
                .text_size(px(10.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("最近访问")),
        );
        column = column.child(row);
    }

    let mut matches = 0usize;
    for (index, (section, label, icon)) in SECTIONS.iter().enumerate() {
        let translated = crate::i18n::t(label);
        if !app.server_settings_query.is_empty()
            && !label.to_lowercase().contains(&app.server_settings_query)
            && !translated
                .to_lowercase()
                .contains(&app.server_settings_query)
        {
            continue;
        }
        matches += 1;
        let active = app.server_settings_section == *section;
        let value = *section;
        let id = format!("server-settings-section-{index}");

        column = column.child(
            div()
                .h(px(36.))
                .px_3()
                .flex()
                .items_center()
                .gap_2()
                .rounded(px(4.))
                .bg(if active {
                    rgb(palette::bg_channel_selected())
                } else {
                    rgb(palette::bg_sidebar())
                })
                .text_size(px(13.))
                .text_color(if active {
                    rgb(palette::text_primary())
                } else {
                    rgb(palette::text_secondary())
                })
                .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                .child(ico(*icon, Size::Small))
                .child(translated)
                .when(
                    active
                        || (*section == crate::app::ServerSettingsSection::JoinRequests
                            && app.join_requests_pending > 0),
                    |el| {
                        let pending = if *section
                            == crate::app::ServerSettingsSection::JoinRequests
                        {
                            app.join_requests_pending
                        } else {
                            0
                        };
                        el.child(
                            div()
                                .flex_1()
                                .flex()
                                .justify_end()
                                .gap_1()
                                .items_center()
                                .when(pending > 0, |row| {
                                    row.child(crate::ui::unread_badge(pending))
                                })
                                .when(active, |row| {
                                    row.child(ico(IconName::Check, Size::XSmall))
                                }),
                        )
                    },
                )
                .id(id)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.select_server_settings_section(value, window, cx);
                })),
        );
    }
    if matches == 0 {
        column = column.child(
            div()
                .px_3()
                .py_2()
                .text_size(px(12.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("没有匹配的设置")),
        );
    }

    column
}
