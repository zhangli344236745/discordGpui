//! 成员频道权限检查：角色来源与最终权限。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::ico;
use crate::ui::theme::palette;

use gpui_kit::assets::IconName;
use gpui_kit::component::{h_flex, v_flex, Size};
use gpui_kit::prelude::FluentBuilder as _;

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    if !app.show_member_perms {
        return div().into_any_element();
    }
    let data = app.member_perm_data.as_ref();
    let allowed: Vec<&str> = data
        .map(|value| value.permissions.iter().map(String::as_str).collect())
        .unwrap_or_default();

    let mut roles = h_flex().flex_wrap().gap_1();
    if let Some(data) = data {
        for role in &data.roles {
            roles = roles.child(
                h_flex()
                    .px_2()
                    .h(px(24.))
                    .gap_1()
                    .items_center()
                    .rounded(px(4.))
                    .bg(rgb(palette::bg_rail()))
                    .text_size(px(11.))
                    .text_color(rgb(role.color))
                    .when(!role.icon.is_empty(), |el| el.child(role.icon.clone()))
                    .child(role.name.clone()),
            );
        }
        if data.is_owner {
            roles = roles.child(
                div()
                    .px_2()
                    .h(px(24.))
                    .flex()
                    .items_center()
                    .rounded(px(4.))
                    .bg(rgb(palette::bg_channel_hover()))
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_dim()))
                    .child(crate::i18n::t("服务器所有者")),
            );
        }
    }

    let mut permissions = v_flex().gap_1();
    for definition in crate::data::PERMISSIONS {
        let granted = allowed.contains(&definition.key);
        permissions = permissions.child(
            h_flex()
                .h(px(26.))
                .px_2()
                .gap_2()
                .items_center()
                .rounded(px(4.))
                .bg(rgb(palette::bg_sidebar()))
                .child(
                    div()
                        .w(px(16.))
                        .text_size(px(12.))
                        .text_color(rgb(if granted {
                            palette::success()
                        } else {
                            palette::text_dim()
                        }))
                        .child(if granted { "✓" } else { "—" }),
                )
                .child(
                    div()
                        .flex_1()
                        .text_size(px(12.))
                        .text_color(rgb(if granted {
                            palette::text_secondary()
                        } else {
                            palette::text_dim()
                        }))
                        .child(definition.label),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_dim()))
                        .child(if granted { "允许" } else { "未授予" }),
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
        .id("member-perms-backdrop")
        .on_click(cx.listener(|this, _, _, cx| this.close_member_permissions(cx)))
        .child(
            v_flex()
                .w(px(520.))
                .max_h(px(620.))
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
                                        .child(format!(
                                            "权限检查 · @{} · #{}",
                                            app.member_perm_name, app.active_channel
                                        )),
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
                                .id("member-perms-close")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.close_member_permissions(cx);
                                })),
                        ),
                )
                .child(
                    v_flex()
                        .p_4()
                        .gap_3()
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(rgb(palette::text_dim()))
                                .child(crate::i18n::t("角色来源")),
                        )
                        .child(roles)
                        .when(app.member_perm_notice.is_some(), |el| {
                            el.child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(rgb(palette::text_secondary()))
                                    .child(app.member_perm_notice.clone().unwrap_or_default()),
                            )
                        })
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(rgb(palette::text_dim()))
                                .child(crate::i18n::t("最终权限（已叠加频道覆盖）")),
                        )
                        .child(div().max_h(px(440.)).overflow_hidden().child(permissions)),
                ),
        )
        .into_any_element()
}
