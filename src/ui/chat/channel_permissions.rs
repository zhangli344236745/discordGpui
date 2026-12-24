//! 频道权限向导：按角色设置频道级权限覆盖。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::data::{ChannelPermissionPreset, PermissionState};
use crate::ui::theme::palette;
use crate::ui::ico;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

fn state_button(
    label: &'static str,
    state: PermissionState,
    current: PermissionState,
    id: String,
    permission: &'static str,
    cx: &mut Context<DiscordApp>,
) -> AnyElement {
    let active = state == current;
    let (text, bg) = match state {
        PermissionState::Unset => (palette::text_secondary(), palette::bg_rail()),
        PermissionState::Allow => (palette::WHITE, palette::accent()),
        PermissionState::Deny => (palette::WHITE, palette::danger()),
    };
    div()
        .px_2()
        .h(px(24.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .bg(rgb(if active { bg } else { palette::bg_rail() }))
        .text_size(px(10.5))
        .text_color(rgb(if active { text } else { palette::text_dim() }))
        .hover(|el| el.text_color(rgb(palette::text_primary())))
        .child(label)
        .id(id)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.set_channel_override(permission.to_string(), state, cx);
        }))
        .into_any_element()
}

fn permission_label(key: &str) -> &'static str {
    crate::data::PERMISSIONS
        .iter()
        .find(|item| item.key == key)
        .map(|item| item.label)
        .unwrap_or("未知权限")
}

fn preview_block(app: &DiscordApp) -> AnyElement {
    let Some(preview) = app.channel_perm_preview.as_ref() else {
        return div().into_any_element();
    };
    let mut list = v_flex().gap_1();
    for item in preview.items.iter().take(6) {
        let changes = item
            .changes
            .iter()
            .map(|change| {
                format!(
                    "{}：{} → {}",
                    permission_label(&change.permission),
                    if change.before { "允许" } else { "未授予" },
                    if change.after { "允许" } else { "未授予" }
                )
            })
            .collect::<Vec<_>>()
            .join("，");
        list = list.child(
            div()
                .px_2()
                .py_1()
                .rounded(px(4.))
                .bg(rgb(palette::bg_sidebar()))
                .text_size(px(10.5))
                .text_color(rgb(palette::text_secondary()))
                .child(format!("{} · {}", item.name, changes)),
        );
    }
    if preview.items.len() > 6 {
        list = list.child(
            div()
                .px_2()
                .text_size(px(10.))
                .text_color(rgb(palette::text_dim()))
                .child(if crate::i18n::is_en() {
                    format!("And {} more members…", preview.items.len() - 6)
                } else {
                    format!("还有 {} 名成员…", preview.items.len() - 6)
                }),
        );
    }
    v_flex()
        .gap_1()
        .child(
            div()
                .text_size(px(10.5))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("影响预览")),
        )
        .child(list)
        .into_any_element()
}

fn batch_panel(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    if !app.channel_perm_batch_open {
        return div().into_any_element();
    }
    let batch_query = app
        .channel_perm_batch_search
        .read(cx)
        .value()
        .trim()
        .to_lowercase();
    let batch_channels: Vec<&crate::data::Channel> = app
        .active_server_ref()
        .categories
        .iter()
        .flat_map(|category| category.channels.iter())
        .filter(|channel| {
            crate::app::channel_perm_batch_matches(&channel.name, &batch_query)
        })
        .collect();
    let mut list = v_flex().gap_1();
    if !batch_channels.is_empty() {
        list = list.child(
            <Input as Sizable>::with_size(Input::new(&app.channel_perm_batch_search), Size::Small)
                .w_full(),
        );
    } else if !app.active_server_ref().categories.is_empty() {
        list = list.child(
            <Input as Sizable>::with_size(Input::new(&app.channel_perm_batch_search), Size::Small)
                .w_full(),
        )
        .child(
            div()
                .px_2()
                .py_1()
                .text_size(px(11.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("没有匹配的频道。")),
        );
    }
    for channel in batch_channels {
            let name = channel.name.clone();
            let selected = app.channel_perm_batch_selected.contains(&name);
            list = list.child(
                h_flex()
                    .h(px(24.))
                    .px_2()
                    .gap_2()
                    .items_center()
                    .rounded(px(4.))
                    .bg(rgb(if selected {
                        palette::bg_channel_hover()
                    } else {
                        palette::bg_sidebar()
                    }))
                    .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                    .child(
                        div()
                            .w(px(14.))
                            .text_size(px(10.))
                            .text_color(rgb(if selected {
                                palette::success()
                            } else {
                                palette::text_dim()
                            }))
                            .child(if selected { "✓" } else { "·" }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .truncate()
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_secondary()))
                            .child(name.clone()),
                    )
                    .id(format!("channel-batch-{}", channel.name))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.toggle_channel_perm_batch_channel(name.clone(), cx);
                    })),
            );
    }
    v_flex()
        .gap_2()
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(rgb(palette::text_dim()))
                        .child(format!(
                            "批量应用到其他频道（已选 {}）",
                            app.channel_perm_batch_selected.len()
                        )),
                )
                .child(
                    div()
                        .h(px(26.))
                        .px_3()
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::accent()))
                        .text_size(px(11.))
                        .text_color(rgb(palette::WHITE))
                        .id("channel-batch-apply")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.apply_channel_permission_batch(cx);
                        }))
                        .child(crate::i18n::t("应用")),
                ),
        )
        .child(div().max_h(px(120.)).overflow_hidden().child(list))
        .into_any_element()
}

fn preset_bar(cx: &mut Context<DiscordApp>) -> AnyElement {
    let mut bar = h_flex().gap_1().items_center();
    bar = bar.child(
        div()
            .text_size(px(10.))
            .text_color(rgb(palette::text_dim()))
            .child(crate::i18n::t("快速模板")),
    );
    for preset in [
        ChannelPermissionPreset::ReadOnly,
        ChannelPermissionPreset::Muted,
        ChannelPermissionPreset::Open,
        ChannelPermissionPreset::Private,
    ] {
        bar = bar.child(
            div()
                .px_2()
                .h(px(24.))
                .flex()
                .items_center()
                .rounded(px(4.))
                .border_1()
                .border_color(rgb(palette::border_default()))
                .text_size(px(10.5))
                .text_color(rgb(palette::text_secondary()))
                .hover(|el| {
                    el.bg(rgb(palette::bg_channel_hover()))
                        .text_color(rgb(palette::text_primary()))
                })
                .id(format!("channel-preset-{}", preset.key()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.apply_channel_permission_preset(preset, cx);
                }))
                .child(preset.label()),
        );
    }
    bar.into_any_element()
}

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    if !app.show_channel_perms {
        return div().into_any_element();
    }
    let role_query = app
        .channel_perm_role_search
        .read(cx)
        .value()
        .trim()
        .to_lowercase();
    let visible_roles: Vec<&crate::data::Role> = app
        .roles
        .iter()
        .filter(|role| crate::app::role_matches_query(&role.name, &role_query))
        .collect();
    let no_role_match = !app.roles.is_empty() && visible_roles.is_empty();
    let mut roles = v_flex().gap_1();
    if app.roles.is_empty() {
        roles = roles.child(
            div()
                .px_2()
                .py_1()
                .text_size(px(11.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("暂无角色")),
        );
    } else if no_role_match {
        roles = roles.child(
            div()
                .px_2()
                .py_1()
                .text_size(px(11.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("没有匹配的角色。")),
        );
    }
    for role in visible_roles {
        let name = role.name.clone();
        let selected = app.channel_perm_role.as_deref() == Some(name.as_str());
        let icon = role.icon.clone();
        roles = roles.child(
            h_flex()
                .h(px(32.))
                .px_2()
                .gap_2()
                .items_center()
                .rounded(px(5.))
                .bg(rgb(if selected {
                    palette::bg_rail()
                } else {
                    palette::bg_sidebar()
                }))
                .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                .when(!icon.is_empty(), |el| el.child(div().child(icon.clone())))
                .when(icon.is_empty(), |el| {
                    el.child(div().w(px(8.)).h(px(8.)).rounded_full().bg(rgb(role.color)))
                })
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .text_size(px(12.5))
                        .text_color(rgb(role.color))
                        .child(name.clone()),
                )
                .id(format!("channel-perm-role-{name}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_channel_perm_role(name.clone(), cx);
                })),
        );
    }

    let mut permissions = v_flex().gap_2();
    for (permission, label) in crate::data::CHANNEL_PERMISSIONS {
        let current = app.channel_override_state(permission);
        permissions = permissions.child(
            v_flex()
                .gap_1()
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(label),
                )
                .child(
                    h_flex()
                        .gap_1()
                        .child(state_button(
                            "继承",
                            PermissionState::Unset,
                            current,
                            format!("channel-perm-inherit-{permission}"),
                            permission,
                            cx,
                        ))
                        .child(state_button(
                            "允许",
                            PermissionState::Allow,
                            current,
                            format!("channel-perm-allow-{permission}"),
                            permission,
                            cx,
                        ))
                        .child(state_button(
                            "拒绝",
                            PermissionState::Deny,
                            current,
                            format!("channel-perm-deny-{permission}"),
                            permission,
                            cx,
                        )),
                ),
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
        .id("channel-permissions-backdrop")
        .on_click(cx.listener(|this, _, _, cx| {
            this.close_channel_permissions(cx);
        }))
        .child(
            v_flex()
                .w(px(560.))
                .max_h(px(600.))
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
                                .child(ico(IconName::Shield, Size::Small))
                                .child(
                                    div()
                                        .text_size(px(14.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette::text_primary()))
                                        .child(if crate::i18n::is_en() {
                                            format!(
                                                "Channel permissions · #{}",
                                                app.channel_perm_channel
                                            )
                                        } else {
                                            format!("频道权限 · #{}", app.channel_perm_channel)
                                        }),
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
                                .id("channel-permissions-close")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.close_channel_permissions(cx);
                                })),
                        ),
                )
                .child(
                    h_flex()
                        .p_4()
                        .gap_4()
                        .items_start()
                        .child(
                            v_flex()
                                .w(px(170.))
                                .flex_shrink_0()
                                .gap_2()
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(rgb(palette::text_dim()))
                                        .child(crate::i18n::t("角色")),
                                )
                                .child(
                                    <Input as Sizable>::with_size(
                                        Input::new(&app.channel_perm_role_search),
                                        Size::Small,
                                    )
                                    .w_full(),
                                )
                                .child(roles),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_3()
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(rgb(palette::text_dim()))
                                        .child(crate::i18n::t("频道覆盖")),
                                )
                                .child(preset_bar(cx))
                                .child(permissions)
                                .when(app.channel_perm_preview.is_some(), |el| {
                                    el.child(preview_block(app))
                                })
                                .child(batch_panel(app, cx)),
                        ),
                )
                .child(
                    h_flex()
                        .px_4()
                        .pb_4()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .flex_1()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_secondary()))
                                .child(app.channel_perm_notice.clone().unwrap_or_else(|| {
                                    "保存后立即生效；继承表示使用服务器级权限".into()
                                })),
                        )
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
                                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                .id("channel-permissions-batch")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_channel_perm_batch(cx);
                                }))
                                .child(if app.channel_perm_batch_open {
                                    "收起批量"
                                } else {
                                    "批量应用"
                                }),
                        )
                        .child(
                            div()
                                .h(px(30.))
                                .px(px(3.))
                                .flex()
                                .items_center()
                                .rounded(px(5.))
                                .bg(rgb(palette::bg_rail()))
                                .text_size(px(12.))
                                .text_color(rgb(palette::text_primary()))
                                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                .id("channel-permissions-preview")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.preview_channel_overrides(cx);
                                }))
                                .child(if app.channel_perm_previewing {
                                    "预览中…"
                                } else {
                                    "预览影响"
                                }),
                        )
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
                                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                .id("channel-permissions-reset")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.reset_channel_overrides(cx);
                                }))
                                .child(crate::i18n::t("重置")),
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
                                .hover(|el| el.bg(rgb(palette::accent_hover())))
                                .id("channel-permissions-save")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.save_channel_overrides(cx);
                                }))
                                .child(crate::i18n::t("保存")),
                        ),
                ),
        )
        .into_any_element()
}
