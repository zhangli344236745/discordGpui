//! 新建服务器 / 新建频道弹层：绝对定位的居中模态框，由 app 顶层挂载。

use std::rc::Rc;

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::data::server_templates;
use crate::ui::theme::palette;
use crate::ui::ico;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

/// 新建服务器弹层：名称输入 + 模板选择，Enter 或点创建提交。
///
/// 三层兄弟结构（外层容器 → 遮罩 + 居中容器 → 卡片）：遮罩带关闭 handler，
/// 卡片不在遮罩里，因此点模板卡不会冒泡把弹层关掉。
pub fn render_server(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let selected = app.create_template.clone();
    let input_empty = app.server_name_input.read(cx).value().trim().is_empty();
    let submit_label = if selected.is_some() {
        "用模板创建"
    } else {
        "创建服务器"
    };

    let mut grid = h_flex().w_full().flex_wrap().gap_2();
    for template in server_templates() {
        let active = selected.as_deref() == Some(template.key);
        let name = template.name;
        let tagline = template.tagline;
        let badge = template.badge;
        let color = template.color;
        let count = template.channel_count();
        let categories = template.categories.len();
        let key = template.key;

        grid = grid.child(
            v_flex()
                .w(px(248.))
                .p_2()
                .gap_1()
                .rounded(px(6.))
                .border_1()
                .border_color(rgb(if active {
                    palette::accent()
                } else {
                    palette::border_default()
                }))
                .bg(rgb(if active {
                    palette::bg_channel_selected()
                } else {
                    palette::bg_sidebar()
                }))
                .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .w(px(32.))
                                .h(px(32.))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(9.))
                                .bg(rgb(color))
                                .text_size(px(14.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(palette::WHITE))
                                .child(badge),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap(px(1.))
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette::text_primary()))
                                        .child(name),
                                )
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(11.))
                                        .text_color(rgb(palette::text_muted()))
                                        .child(tagline),
                                ),
                        )
                        .when(active, |el| {
                            el.child(
                                ico(IconName::Check, Size::XSmall)
                                    .text_color(rgb(palette::accent())),
                            )
                        }),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_dim()))
                        .child(if crate::i18n::is_en() {
                            format!("{categories} categories · {count} channels")
                        } else {
                            format!("{categories} 个分类 · {count} 个频道")
                        }),
                )
                .id(format!("create-template-{key}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_create_template(key, cx);
                })),
        );
    }

    let hint = match selected.as_deref() {
        Some(_) if input_empty => "名称留空时用模板名；创建后会自动走一遍欢迎屏幕。",
        Some(_) => "模板会铺好分类与频道，并带上介绍和社区规则。",
        None => "不选模板就只创建一个带「闲聊」的空白服务器。",
    };

    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .bg(rgba(0x00000099))
                .id("create-server-backdrop")
                .on_click(cx.listener(|this, _, _, _| this.close_create_server())),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    v_flex()
                        .w(px(560.))
                        .gap_4()
                        .p_5()
                        .rounded(px(10.))
                        .bg(rgb(palette::bg_chat()))
                        .border_1()
                        .border_color(rgb(palette::border_default()))
                        .shadow_lg()
                        .id("create-server-card")
                        .child(
                            h_flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .items_center()
                                        .child(
                                            div()
                                                .w(px(34.))
                                                .h(px(34.))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .rounded(px(8.))
                                                .bg(rgb(palette::bg_channel_hover()))
                                                .child(ico(IconName::Users, Size::Small)),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(18.))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(palette::text_primary()))
                                                .child(crate::i18n::t("创建服务器")),
                                        ),
                                )
                                .child(crate::ui::close_button(
                                    "create-server-close",
                                    Box::new(|this, _, _| this.close_create_server()),
                                    cx,
                                )),
                        )
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(rgb(palette::text_muted()))
                                .child(crate::i18n::t("起个名字，或挑一个模板把分类和频道一次铺好。")),
                        )
                        .child(
                            v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(palette::text_secondary()))
                                        .child(crate::i18n::t("服务器名称")),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .rounded(px(6.))
                                        .bg(rgb(palette::bg_composer()))
                                        .child(
                                            <Input as Sizable>::with_size(
                                                Input::new(&app.server_name_input),
                                                Size::Large,
                                            )
                                            .w_full(),
                                        ),
                                ),
                        )
                        .child(
                            v_flex()
                                .gap_2()
                                .child(
                                    h_flex()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            div()
                                                .text_size(px(11.))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rgb(palette::text_secondary()))
                                                .child(crate::i18n::t("从模板开始（可选）")),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(11.))
                                                .text_color(rgb(palette::text_dim()))
                                                .child(crate::i18n::t("再点一次取消选择")),
                                        ),
                                )
                                .child(grid),
                        )
                        .when(!app.public_templates.is_empty(), |el| {
                            let mut chips = h_flex().flex_wrap().gap_1();
                            for (index, template) in app.public_templates.iter().enumerate() {
                                let code = template.code.clone();
                                chips = chips.child(crate::ui::filter_chip(
                                    format!("{} · {}", template.name, template.usage_count),
                                    false,
                                    format!("public-template-{index}"),
                                    Box::new(move |this, window, cx| {
                                        this.use_public_template(code.clone(), window, cx)
                                    }),
                                    cx,
                                ));
                            }
                            el.child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(palette::text_secondary()))
                                            .child(crate::i18n::t("热门模板")),
                                    )
                                    .child(chips),
                            )
                        })
                        .child(
                            v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(palette::text_secondary()))
                                        .child(crate::i18n::t("或用模板码")),
                                )
                                .child(
                                    h_flex()
                                        .w_full()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .rounded(px(6.))
                                                .bg(rgb(palette::bg_composer()))
                                                .child(
                                                    <Input as Sizable>::with_size(
                                                        Input::new(&app.template_code_input),
                                                        Size::Small,
                                                    )
                                                    .w_full(),
                                                ),
                                        )
                                        .child(crate::ui::filter_chip(
                                            crate::i18n::t("预览模板"),
                                            false,
                                            "template-code-preview",
                                            Box::new(|this, _, cx| {
                                                this.preview_server_template(cx)
                                            }),
                                            cx,
                                        )),
                                )
                                .when(app.template_preview_notice.is_some(), |el| {
                                    el.child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(rgb(palette::danger()))
                                            .child(
                                                app.template_preview_notice
                                                    .unwrap_or_default(),
                                            ),
                                    )
                                })
                                .when(!app.template_preview_categories.is_empty(), |el| {
                                    let mut panel = v_flex()
                                        .w_full()
                                        .gap_2()
                                        .p_2()
                                        .rounded(px(6.))
                                        .bg(rgb(palette::bg_sidebar()))
                                        .child(
                                            h_flex()
                                                .w_full()
                                                .items_center()
                                                .justify_between()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .min_w_0()
                                                        .truncate()
                                                        .text_size(px(12.))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(rgb(palette::text_primary()))
                                                        .child(format!(
                                                            "{} · {}",
                                                            app.template_preview_name,
                                                            app.template_preview_code
                                                        )),
                                                )
                                                .child(
                                                    div()
                                                        .flex_shrink_0()
                                                        .text_size(px(11.))
                                                        .text_color(rgb(palette::text_dim()))
                                                        .child(if crate::i18n::is_en() {
                                                            format!(
                                                                "{} uses",
                                                                app.template_preview_usage
                                                            )
                                                        } else {
                                                            format!(
                                                                "使用 {} 次",
                                                                app.template_preview_usage
                                                            )
                                                        }),
                                                ),
                                        );
                                    if !app.template_preview_description.is_empty() {
                                        panel = panel.child(
                                            div()
                                                .text_size(px(11.))
                                                .text_color(rgb(palette::text_muted()))
                                                .child(app.template_preview_description.clone()),
                                        );
                                    }
                                    for category in &app.template_preview_categories {
                                        let mut channels = h_flex().flex_wrap().gap_1();
                                        for channel in &category.channels {
                                            let prefix = match channel.kind.as_str() {
                                                "voice" | "stage" => "#",
                                                "forum" => "▤",
                                                _ => "#",
                                            };
                                            channels = channels.child(
                                                div()
                                                    .px_1()
                                                    .rounded(px(3.))
                                                    .bg(rgb(palette::bg_channel_hover()))
                                                    .text_size(px(10.))
                                                    .text_color(rgb(palette::text_secondary()))
                                                    .child(format!(
                                                        "{prefix}{}",
                                                        channel.name
                                                    )),
                                            );
                                        }
                                        panel = panel.child(
                                            v_flex()
                                                .gap_1()
                                                .child(
                                                    div()
                                                        .text_size(px(11.))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(rgb(palette::text_muted()))
                                                        .child(category.name.clone()),
                                                )
                                                .child(channels),
                                        );
                                    }
                                    el.child(panel)
                                })
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .text_color(rgb(palette::text_dim()))
                                        .child(crate::i18n::t(
                                            "填写模板码时将使用该模板，忽略上方卡片。",
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_dim()))
                                .child(hint),
                        )
                        .child(
                            h_flex()
                                .justify_end()
                                .gap_2()
                                .mt_1()
                                .child(
                                    div()
                                        .h(px(36.))
                                        .px_4()
                                        .flex()
                                        .items_center()
                                        .rounded(px(4.))
                                        .text_size(px(13.))
                                        .text_color(rgb(palette::text_secondary()))
                                        .hover(|el| el.text_color(rgb(palette::text_primary())))
                                        .child(crate::i18n::t("取消"))
                                        .id("create-server-cancel")
                                        .on_click(cx.listener(|this, _, _, _| {
                                            this.close_create_server();
                                        })),
                                )
                                .child(
                                    div()
                                        .h(px(36.))
                                        .px_4()
                                        .flex()
                                        .items_center()
                                        .rounded(px(4.))
                                        .bg(rgb(palette::accent()))
                                        .text_color(rgb(palette::WHITE))
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .hover(|el| el.bg(rgb(palette::accent_hover())))
                                        .child(submit_label)
                                        .id("create-server-submit")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.create_server(window, cx);
                                        })),
                                ),
                        ),
                ),
        )
}

/// 新建频道弹层：在当前服务器第一个分类下创建文字频道。
pub fn render_channel(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let mut kinds = h_flex().gap_2();
    for (key, label) in [
        ("text", "文字"),
        ("voice", "语音"),
        ("forum", "论坛"),
        ("stage", "Stage"),
    ] {
        let active = app.create_channel_kind == key;
        kinds = kinds.child(
            div()
                .flex_1()
                .h(px(30.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .bg(rgb(if active {
                    palette::accent()
                } else {
                    palette::bg_rail()
                }))
                .text_size(px(12.))
                .text_color(if active {
                    rgb(palette::WHITE)
                } else {
                    rgb(palette::text_secondary())
                })
                .id(format!("create-channel-kind-{key}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.set_create_channel_kind(key, cx);
                }))
                .child(label),
        );
    }
    dialog(
        "创建频道",
        if crate::i18n::is_en() {
            format!(
                "Create a text, voice, forum or stage channel under {}.",
                app.active_server_ref().name
            )
        } else {
            format!(
                "在 {} 下新建文字、语音、论坛或 Stage 频道。",
                app.active_server_ref().name
            )
        },
        "频道名称",
        "创建频道",
        IconName::Hash,
        v_flex()
            .w_full()
            .gap_2()
            .child(kinds)
            .child(
                <Input as Sizable>::with_size(Input::new(&app.channel_name_input), Size::Large)
                    .w_full(),
            ),
        "create-channel",
        |this, window, cx| this.create_channel(window, cx),
        |this, _, _| this.close_create_channel(),
        cx,
    )
}

/// 通用模态框骨架：遮罩 + 居中卡片 + 输入框 + 取消/确认。
/// 供 create_dialog 与 topic_dialog 共用，新增弹层直接调用它即可。
#[allow(clippy::too_many_arguments)]
pub(crate) fn dialog<Submit, Cancel>(
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    input_placeholder: &'static str,
    submit_label: &'static str,
    icon: IconName,
    input: impl IntoElement,
    id_prefix: &'static str,
    submit: Submit,
    cancel: Cancel,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement
where
    Submit: Fn(&mut DiscordApp, &mut Window, &mut Context<DiscordApp>) + 'static,
    Cancel: Fn(&mut DiscordApp, &mut Window, &mut Context<DiscordApp>) + 'static,
{
    dialog_inner(
        title,
        subtitle,
        input_placeholder,
        submit_label,
        icon,
        input,
        id_prefix,
        submit,
        cancel,
        None,
        cx,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn dialog_with_banner<Submit, Cancel>(
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    input_placeholder: &'static str,
    submit_label: &'static str,
    icon: IconName,
    input: impl IntoElement,
    id_prefix: &'static str,
    banner: AnyElement,
    submit: Submit,
    cancel: Cancel,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement
where
    Submit: Fn(&mut DiscordApp, &mut Window, &mut Context<DiscordApp>) + 'static,
    Cancel: Fn(&mut DiscordApp, &mut Window, &mut Context<DiscordApp>) + 'static,
{
    dialog_inner(
        title,
        subtitle,
        input_placeholder,
        submit_label,
        icon,
        input,
        id_prefix,
        submit,
        cancel,
        Some(banner),
        cx,
    )
}

#[allow(clippy::too_many_arguments)]
fn dialog_inner<Submit, Cancel>(
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    input_placeholder: &'static str,
    submit_label: &'static str,
    icon: IconName,
    input: impl IntoElement,
    id_prefix: &'static str,
    submit: Submit,
    cancel: Cancel,
    banner: Option<AnyElement>,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement
where
    Submit: Fn(&mut DiscordApp, &mut Window, &mut Context<DiscordApp>) + 'static,
    Cancel: Fn(&mut DiscordApp, &mut Window, &mut Context<DiscordApp>) + 'static,
{
    let _ = input_placeholder;
    let title = title.into();
    let subtitle = subtitle.into();
    // 三个关闭入口（遮罩/X/取消）共享同一个闭包，用 Rc 避免重复移动。
    let cancel = Rc::new(cancel);

    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(rgba(0x00000099))
        .id(format!("{id_prefix}-backdrop"))
        .on_click(cx.listener({
            let cancel = cancel.clone();
            move |this, _, window, cx| {
                (*cancel)(this, window, cx);
                cx.notify();
            }
        }))
        .child(
            v_flex()
                .w(px(440.))
                .gap_4()
                .p_5()
                .rounded(px(10.))
                .bg(rgb(palette::bg_chat()))
                .border_1()
                .border_color(rgb(palette::border_default()))
                .shadow_lg()
                .id(format!("{id_prefix}-card"))
                .child(
                    h_flex()
                        .items_center()
                        .justify_between()
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(
                                    div()
                                        .w(px(34.))
                                        .h(px(34.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded(px(8.))
                                        .bg(rgb(palette::bg_channel_hover()))
                                        .child(ico(icon, Size::Small)),
                                )
                                .child(
                                    div()
                                        .text_size(px(18.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(palette::text_primary()))
                                        .child(title),
                                ),
                        )
                        .child(crate::ui::close_button(
                            format!("{id_prefix}-close"),
                            {
                                let cancel = cancel.clone();
                                Box::new(move |this, window, cx| (*cancel)(this, window, cx))
                            },
                            cx,
                        )),
                )
                .child(banner.unwrap_or_else(|| div().into_any_element()))
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(rgb(palette::text_muted()))
                        .child(subtitle),
                )
                .child(
                    v_flex()
                        .gap_1()
                        .child(
                            div()
                                .text_size(px(11.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(palette::text_secondary()))
                                .child(input_placeholder),
                        )
                        .child(
                            div()
                                .w_full()
                                .rounded(px(6.))
                                .bg(rgb(palette::bg_composer()))
                                .child(input),
                        ),
                )
                .child(
                    h_flex()
                        .justify_end()
                        .gap_2()
                        .mt_1()
                        .child(
                            div()
                                .h(px(36.))
                                .px_4()
                                .flex()
                                .items_center()
                                .rounded(px(4.))
                                .text_size(px(13.))
                                .text_color(rgb(palette::text_secondary()))
                                .hover(|el| el.text_color(rgb(palette::text_primary())))
                                .child(crate::i18n::t("取消"))
                                .id(format!("{id_prefix}-cancel"))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    (*cancel)(this, window, cx);
                                    cx.notify();
                                })),
                        )
                        .child(
                            div()
                                .h(px(36.))
                                .px_4()
                                .flex()
                                .items_center()
                                .rounded(px(4.))
                                .bg(rgb(palette::accent()))
                                .text_color(rgb(palette::WHITE))
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .hover(|el| el.bg(rgb(palette::accent_hover())))
                                .child(submit_label)
                                .id(format!("{id_prefix}-submit"))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    submit(this, window, cx);
                                })),
                        ),
                ),
        )
}
