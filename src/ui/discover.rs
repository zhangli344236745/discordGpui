//! 探索页：整屏浏览可加入的公开服务器，支持关键词搜索与分类筛选。

use gpui_kit::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

use crate::app::DiscordApp;
use crate::ui::ico;
use crate::ui::theme::palette;

/// 分类筛选项；「全部」对应 discover_category = None。
const CATEGORIES: [&str; 7] = ["全部", "游戏", "科技", "设计", "音乐", "学习", "影视"];

/// 探索页整体布局：顶栏（标题/搜索/关闭）+ 可滚动内容区。
pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    v_flex()
        .relative()
        .flex_1()
        .min_w_0()
        .h_full()
        .bg(rgb(palette::bg_chat()))
        .child(
            h_flex()
                .h(px(48.))
                .flex_shrink_0()
                .px_6()
                .gap_3()
                .items_center()
                .border_b_1()
                .border_color(rgb(palette::bg_header_border()))
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(ico(IconName::Compass, Size::Medium).text_color(rgb(palette::text_dim())))
                        .child(
                            div()
                                .text_size(px(16.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::text_primary()))
                                .child(crate::i18n::t("探索")),
                        ),
                )
                .child(
                    h_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .px_2()
                        .h(px(28.))
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_rail()))
                        .child(
                            <Input as Sizable>::with_size(Input::new(&app.discover_search), Size::XSmall)
                                .flex_1(),
                        )
                        .child(ico(IconName::Search, Size::XSmall).text_color(rgb(palette::text_dim()))),
                )
                .child(crate::ui::close_button(
                    "discover-close",
                    Box::new(|this, window, cx| this.close_discover(window, cx)),
                    cx,
                )),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .id("discover-scroll")
                .overflow_y_scroll()
                .child(content(app, cx)),
        )
        .when(app.template_detail.is_some(), |el| {
            el.child(template_detail_modal(app, cx))
        })
        .when(app.template_apply_target.is_some(), |el| {
            el.child(template_apply_modal(app, cx))
        })
        .when(app.template_report_target.is_some(), |el| {
            el.child(template_report_modal(app, cx))
        })
}

/// 内容区：标题说明 + 分类 chips + 服务器卡片网格 / 空状态。
fn content(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let query = app.discover_filter.trim().to_lowercase();
    let category = app.discover_category;

    let matches: Vec<(usize, &crate::data::DiscoverServer)> = app
        .discover_servers
        .iter()
        .enumerate()
        .filter(|(_, entry)| {
            let in_category = category.map(|value| entry.category == value).unwrap_or(true);
            let in_query = query.is_empty()
                || entry.name.to_lowercase().contains(&query)
                || entry.description.to_lowercase().contains(&query)
                || entry.category.contains(&query.as_str());
            let in_favorites =
                !app.discover_favorites_only || app.discover_favorites.contains(&entry.id);
            in_category && in_query && in_favorites
        })
        .collect();

    let mode_row = h_flex()
        .flex_wrap()
        .gap_2()
        .child(crate::ui::filter_chip(
            crate::i18n::t("服务器"),
            !app.discover_templates_mode,
            "discover-mode-servers",
            Box::new(|this, _, cx| this.set_discover_templates_mode(false, cx)),
            cx,
        ))
        .child(crate::ui::filter_chip(
            crate::i18n::t("模板"),
            app.discover_templates_mode,
            "discover-mode-templates",
            Box::new(|this, _, cx| this.set_discover_templates_mode(true, cx)),
            cx,
        ));
    if app.discover_templates_mode {
        return templates_content(app, cx, mode_row);
    }

    let mut chips = h_flex().flex_wrap().gap_2();
    for (index, label) in CATEGORIES.iter().enumerate() {
        let selected = match app.discover_category {
            None => *label == "全部",
            Some(current) => *label == current,
        };
        let id = format!("discover-category-{index}");

        chips = chips.child(crate::ui::filter_chip(
            crate::i18n::t(label),
            selected,
            id,
            Box::new(move |this, _, cx| {
                let value = if *label == "全部" { None } else { Some(*label) };
                this.set_discover_category(value, cx);
            }),
            cx,
        ));
    }

    if let Some(note) = &app.discover_notice {
        chips = chips.child(
            div()
                .px_2()
                .text_size(px(11.))
                .text_color(rgb(palette::danger()))
                .child(note.clone()),
        );
    }
    let favorites_only = app.discover_favorites_only;
    chips = chips.child(crate::ui::filter_chip(
        crate::i18n::t("收藏"),
        favorites_only,
        "discover-favorites-only",
        Box::new(move |this, _, cx| {
            this.set_discover_favorites_only(!favorites_only, cx);
        }),
        cx,
    ));

    let filtered = matches.len();
    let mut grid = h_flex().flex_wrap().gap_3();
    if matches.is_empty() {
        grid = grid.child(
            v_flex()
                .w_full()
                .py(px(56.))
                .gap_2()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .w(px(56.))
                        .h(px(56.))
                        .rounded_full()
                        .bg(rgb(palette::bg_welcome_icon()))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(rgb(palette::text_primary()))
                        .child(ico(IconName::Compass, Size::Large)),
                )
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(palette::text_primary()))
                        .child(crate::i18n::t("没有找到匹配的服务器")),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_muted()))
                        .child(crate::i18n::t("换个关键词，或切回「全部」分类看看")),
                ),
        );
    } else {
        for (index, entry) in matches {
            grid = grid.child(card(index, entry, app, cx));
        }
    }

    v_flex()
        .w_full()
        .p(px(24.))
        .gap(px(16.))
        .child(
            v_flex()
                .gap_1()
                .child(
                    div()
                        .text_size(px(24.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(crate::i18n::t("发现服务器")),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(rgb(palette::text_muted()))
                        .child(crate::i18n::t("挑一个感兴趣的社区加入，加入后会出现在左侧服务器栏。")),
                ),
        )
        .child(mode_row)
        .when(app.discover_detail.is_some(), |el| {
            el.child(detail_card(app, cx))
        })
        .when(!app.discover_recommended.is_empty(), |el| {
            el.child(
                v_flex()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::text_primary()))
                            .child(crate::i18n::t("为你推荐")),
                    )
                    .child(recommended_row(app, cx)),
            )
        })
        .child(chips)
        .child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::text_dim()))
                .child(if crate::i18n::is_en() {
                    if filtered == app.discover_servers.len() {
                        format!("{filtered} servers")
                    } else {
                        format!(
                            "Showing {filtered} / {} servers",
                            app.discover_servers.len()
                        )
                    }
                } else if filtered == app.discover_servers.len() {
                    format!("共 {} 个服务器", filtered)
                } else {
                    format!("筛选出 {filtered} / {} 个服务器", app.discover_servers.len())
                }),
        )
        .child(grid)
        .when(app.discover_has_more, |el| {
            el.child(
                h_flex().w_full().justify_center().pt_2().child(
                    div()
                        .h(px(32.))
                        .px_4()
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_rail()))
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_secondary()))
                        .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                        .id("discover-load-more")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.load_more_discover(cx);
                        }))
                        .child(crate::i18n::t(if app.discover_loading {
                            "加载中…"
                        } else {
                            "加载更多"
                        })),
                ),
            )
        })
}

fn template_detail_modal(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let Some(template) = &app.template_detail else {
        return div();
    };
    let code = template.code.clone();
    let detail_template = template.clone();
    let report_template = template.clone();
    let mut preview = v_flex().w_full().gap_2();
    if app.template_detail_loading {
        preview = preview.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::text_muted()))
                .child(crate::i18n::t("正在加载模板…")),
        );
    } else if app.template_detail_preview.is_empty() {
        preview = preview.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("模板结构加载失败")),
        );
    } else {
        for category in &app.template_detail_preview {
            let mut channels = h_flex().flex_wrap().gap_1();
            for channel in &category.channels {
                let prefix = match channel.kind.as_str() {
                    "voice" | "stage" => "🔊",
                    "forum" => "▤",
                    _ => "#",
                };
                channels = channels.child(
                    div()
                        .px_1()
                        .rounded(px(3.))
                        .bg(rgb(palette::bg_channel_hover()))
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(format!("{prefix}{}", channel.name)),
                );
            }
            preview = preview.child(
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
    }

    let card = v_flex()
        .absolute()
        .left(px(240.))
        .top(px(84.))
        .w(px(480.))
        .max_h(px(640.))
        .gap_3()
        .p_5()
        .rounded(px(10.))
        .bg(rgb(palette::bg_chat()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .shadow_lg()
        .child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    v_flex()
                        .min_w_0()
                        .gap(px(2.))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(17.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(palette::text_primary()))
                                .child(template.name.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_dim()))
                                .child(format!(
                                    "{} · {} {} · {} {}",
                                    template.code,
                                    template.usage_count,
                                    crate::i18n::t("次使用"),
                                    template.categories,
                                    crate::i18n::t("个分类")
                                )),
                        ),
                )
                .child(crate::ui::close_button(
                    "template-detail-close",
                    Box::new(|this, _, cx| this.close_template_detail(cx)),
                    cx,
                )),
        )
        .when(!template.description.is_empty(), |el| {
            el.child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_muted()))
                    .child(template.description.clone()),
            )
        })
        .child(
            div()
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette::text_secondary()))
                .child(crate::i18n::t("模板结构")),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .id("template-detail-scroll")
                .overflow_y_scroll()
                .child(preview),
        )
        .child(
            h_flex()
                .w_full()
                .justify_end()
                .gap_2()
                .child(crate::ui::filter_chip(
                    crate::i18n::t("举报模板"),
                    false,
                    "template-detail-report",
                    Box::new(move |this, window, cx| {
                        this.open_template_report(report_template.clone(), window, cx)
                    }),
                    cx,
                ))
                .child(crate::ui::filter_chip(
                    crate::i18n::t("应用到服务器"),
                    false,
                    "template-detail-apply",
                    Box::new(move |this, _, cx| {
                        this.open_template_apply(detail_template.clone(), cx)
                    }),
                    cx,
                ))
                .child(crate::ui::filter_chip(
                    crate::i18n::t("用模板创建"),
                    true,
                    "template-detail-use",
                    Box::new(move |this, window, cx| {
                        this.close_template_detail(cx);
                        this.open_create_server_with_template(code.clone(), window, cx);
                    }),
                    cx,
                )),
        );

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
                .id("template-detail-backdrop")
                .on_click(cx.listener(|this, _, _, cx| this.close_template_detail(cx))),
        )
        .child(card)
}

fn template_apply_modal(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let Some(template) = &app.template_apply_target else {
        return div();
    };
    let mut rows = v_flex().w_full().gap_1();
    for (index, server) in app.servers.iter().enumerate() {
        let Some(server_id) = app.remote.servers.get(&server.name).cloned() else {
            continue;
        };
        rows = rows.child(
            h_flex()
                .w_full()
                .px_2()
                .py_1()
                .gap_2()
                .items_center()
                .rounded(px(4.))
                .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                .id(format!("template-apply-server-{index}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.apply_template_to_server(server_id.clone(), cx)
                }))
                .child(ico(IconName::Server, Size::XSmall))
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .text_size(px(13.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(server.name.clone()),
                ),
        );
    }

    let card = v_flex()
        .absolute()
        .left(px(300.))
        .top(px(120.))
        .w(px(420.))
        .max_h(px(520.))
        .gap_3()
        .p_4()
        .rounded(px(10.))
        .bg(rgb(palette::bg_chat()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .shadow_lg()
        .child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    v_flex()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(px(15.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::text_primary()))
                                .child(crate::i18n::t("应用模板到服务器")),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_muted()))
                                .child(format!(
                                    "{} · {}",
                                    template.name, template.code
                                )),
                        ),
                )
                .child(crate::ui::close_button(
                    "template-apply-close",
                    Box::new(|this, _, cx| this.close_template_apply(cx)),
                    cx,
                )),
        )
        .child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t(
                    "只补齐缺失的分类与频道，已存在的同名项会跳过。",
                )),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .id("template-apply-scroll")
                .overflow_y_scroll()
                .child(rows),
        );
    let card = if let Some(notice) = app.template_apply_notice {
        card.child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::accent()))
                .child(crate::i18n::t(notice)),
        )
    } else {
        card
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
                .id("template-apply-backdrop")
                .on_click(cx.listener(|this, _, _, cx| this.close_template_apply(cx))),
        )
        .child(card)
}

fn template_report_modal(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let Some(template) = &app.template_report_target else {
        return div();
    };
    let reasons: [(&'static str, &'static str); 4] = [
        ("spam", "垃圾信息"),
        ("abuse", "侵权内容"),
        ("fraud", "欺诈"),
        ("other", "其他"),
    ];
    let mut chips = h_flex().flex_wrap().gap_1();
    for (index, (value, label)) in reasons.iter().enumerate() {
        let selected = app.template_report_reason == *value;
        let value = *value;
        chips = chips.child(crate::ui::filter_chip(
            crate::i18n::t(label),
            selected,
            format!("template-report-reason-{index}"),
            Box::new(move |this, _, cx| this.set_template_report_reason(value, cx)),
            cx,
        ));
    }

    let mut card = v_flex()
        .absolute()
        .left(px(320.))
        .top(px(140.))
        .w(px(420.))
        .gap_3()
        .p_4()
        .rounded(px(10.))
        .bg(rgb(palette::bg_chat()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .shadow_lg()
        .child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    v_flex()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(px(15.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::text_primary()))
                                .child(crate::i18n::t("举报模板")),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_muted()))
                                .child(format!(
                                    "{} · {}",
                                    template.name, template.code
                                )),
                        ),
                )
                .child(crate::ui::close_button(
                    "template-report-close",
                    Box::new(|this, _, cx| this.close_template_report(cx)),
                    cx,
                )),
        )
        .child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("选择原因，平台管理员会审核处理。")),
        )
        .child(chips)
        .child(
            div()
                .w_full()
                .rounded(px(6.))
                .bg(rgb(palette::bg_composer()))
                .child(<Input as Sizable>::with_size(
                    Input::new(&app.template_report_detail),
                    Size::Small,
                )
                .w_full()),
        )
        .child(
            h_flex().w_full().justify_end().child(crate::ui::filter_chip(
                crate::i18n::t("提交举报"),
                true,
                "template-report-submit",
                Box::new(|this, _, cx| this.submit_template_report(cx)),
                cx,
            )),
        );
    if let Some(notice) = app.template_report_notice {
        card = card.child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::accent()))
                .child(crate::i18n::t(notice)),
        );
    }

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
                .id("template-report-backdrop")
                .on_click(cx.listener(|this, _, _, cx| this.close_template_report(cx))),
        )
        .child(card)
}

fn templates_content(
    app: &DiscordApp,
    cx: &mut Context<DiscordApp>,
    mode_row: impl IntoElement,
) -> Div {
    let query = app.discover_filter.trim().to_lowercase();
    let matches: Vec<(usize, &crate::data::SavedServerTemplate)> = app
        .discover_templates
        .iter()
        .enumerate()
        .filter(|(_, template)| {
            query.is_empty()
                || template.name.to_lowercase().contains(&query)
                || template.description.to_lowercase().contains(&query)
        })
        .collect();

    let mut grid = h_flex().flex_wrap().gap_3();
    if app.discover_templates_loading && app.discover_templates.is_empty() {
        grid = grid.child(
            div()
                .py(px(48.))
                .text_size(px(12.))
                .text_color(rgb(palette::text_muted()))
                .child(crate::i18n::t("正在加载模板…")),
        );
    } else if matches.is_empty() {
        grid = grid.child(
            v_flex()
                .w_full()
                .py(px(56.))
                .gap_2()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .w(px(56.))
                        .h(px(56.))
                        .rounded_full()
                        .bg(rgb(palette::bg_welcome_icon()))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(rgb(palette::text_primary()))
                        .child(ico(IconName::LayoutTemplate, Size::Large)),
                )
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(palette::text_primary()))
                        .child(crate::i18n::t("没有找到匹配的模板")),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_muted()))
                        .child(crate::i18n::t("换个关键词试试")),
                ),
        );
    } else {
        for (index, template) in matches {
            grid = grid.child(template_card(index, template, cx));
        }
    }

    let count = app.discover_templates.len();
    v_flex()
        .w_full()
        .p(px(24.))
        .gap(px(16.))
        .child(
            v_flex()
                .gap_1()
                .child(
                    div()
                        .text_size(px(24.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(crate::i18n::t("模板目录")),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(rgb(palette::text_muted()))
                        .child(crate::i18n::t(
                            "用社区分享的分类与频道结构快速创建服务器。",
                        )),
                ),
        )
        .child(mode_row)
        .child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_dim()))
                        .child(if crate::i18n::is_en() {
                            format!("{} templates", count)
                        } else {
                            format!("共 {count} 个模板")
                        }),
                )
                .child(
                    h_flex()
                        .gap_1()
                        .child(crate::ui::filter_chip(
                            crate::i18n::t("热门"),
                            app.discover_templates_sort == "popular",
                            "discover-templates-sort-popular",
                            Box::new(|this, _, cx| {
                                this.set_discover_templates_sort("popular", cx)
                            }),
                            cx,
                        ))
                        .child(crate::ui::filter_chip(
                            crate::i18n::t("最新"),
                            app.discover_templates_sort == "recent",
                            "discover-templates-sort-recent",
                            Box::new(|this, _, cx| {
                                this.set_discover_templates_sort("recent", cx)
                            }),
                            cx,
                        )),
                ),
        )
        .child(grid)
}

fn template_card(
    index: usize,
    template: &crate::data::SavedServerTemplate,
    cx: &mut Context<DiscordApp>,
) -> Div {
    let code = template.code.clone();
    let detail = template.clone();
    let usage = template.usage_count;
    let categories = template.categories;
    let channels = template.channels;
    v_flex()
        .w(px(300.))
        .min_h(px(164.))
        .p(px(16.))
        .gap_2()
        .rounded(px(8.))
        .bg(rgb(palette::bg_sidebar()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .hover(|el| el.border_color(rgb(palette::accent())))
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
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(template.name.clone()),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_dim()))
                        .child(if crate::i18n::is_en() {
                            format!("{usage} uses")
                        } else {
                            format!("{usage} 次")
                        }),
                ),
        )
        .when(!template.description.is_empty(), |el| {
            el.child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_muted()))
                    .child(template.description.clone()),
            )
        })
        .child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::text_dim()))
                .child(if crate::i18n::is_en() {
                    format!("{categories} categories · {channels} channels · {}", template.code)
                } else {
                    format!("{categories} 个分类 · {channels} 个频道 · {}", template.code)
                }),
        )
        .child(div().flex_1())
        .child(
            h_flex()
                .w_full()
                .justify_end()
                .gap_2()
                .child(crate::ui::filter_chip(
                    crate::i18n::t("查看结构"),
                    false,
                    format!("discover-template-detail-{index}"),
                    Box::new(move |this, _, cx| {
                        this.open_template_detail(detail.clone(), cx)
                    }),
                    cx,
                ))
                .child(crate::ui::filter_chip(
                    crate::i18n::t("用模板创建"),
                    false,
                    format!("discover-template-use-{index}"),
                    Box::new(move |this, window, cx| {
                        this.open_create_server_with_template(code.clone(), window, cx)
                    }),
                    cx,
                )),
        )
}

fn detail_card(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let Some(detail) = &app.discover_detail else {
        return div();
    };
    let mut channels = h_flex().flex_wrap().gap_2();
    let mut has_channels = false;
    for (_, items) in &detail.categories {
        for (name, kind) in items {
            has_channels = true;
            channels = channels.child(
                div()
                    .px_2()
                    .h(px(22.))
                    .flex()
                    .items_center()
                    .rounded(px(4.))
                    .bg(rgb(palette::bg_rail()))
                    .text_size(px(10.))
                    .text_color(rgb(palette::text_secondary()))
                    .child(format!(
                        "{} {}",
                        if kind == "voice" { "🔊" } else { "#" },
                        name
                    )),
            );
        }
    }
    for (name, kind) in &detail.uncategorized {
        has_channels = true;
        channels = channels.child(
            div()
                .px_2()
                .h(px(22.))
                .flex()
                .items_center()
                .rounded(px(4.))
                .bg(rgb(palette::bg_rail()))
                .text_size(px(10.))
                .text_color(rgb(palette::text_secondary()))
                .child(format!(
                    "{} {}",
                    if kind == "voice" { "🔊" } else { "#" },
                    name
                )),
        );
    }
    if !has_channels {
        channels = channels.child(
            div()
                .text_size(px(10.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("暂无公开频道")),
        );
    }

    let mut rules = v_flex().gap_1();
    for (title, body) in &detail.rules {
        rules = rules.child(
            v_flex()
                .gap_0()
                .child(
                    div()
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(title.clone()),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_muted()))
                        .child(body.clone()),
                ),
        );
    }

    let server_id = detail.id.clone();
    let server_name = detail.name.clone();
    let joined = detail.joined;
    v_flex()
        .w_full()
        .p_4()
        .gap_3()
        .rounded(px(10.))
        .bg(rgb(palette::bg_sidebar()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .when(!detail.banner_url.is_empty(), |el| {
            if let Some(render) = app.ensure_image(&detail.banner_url, cx) {
                el.child(
                    img(ImageSource::Render(render))
                        .w_full()
                        .h(px(96.))
                        .rounded(px(8.))
                        .object_fit(ObjectFit::Cover),
                )
            } else {
                el
            }
        })
        .child(
            h_flex()
                .gap_3()
                .items_start()
                .child(crate::ui::server_icon(
                    app,
                    &detail.icon_url,
                    &detail.badge(),
                    detail.color,
                    px(52.),
                    cx,
                ))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(
                                    div()
                                        .text_size(px(18.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(palette::text_primary()))
                                        .child(detail.name.clone()),
                                )
                                .child(
                                    div()
                                        .px_2()
                                        .h(px(18.))
                                        .flex()
                                        .items_center()
                                        .rounded_full()
                                        .bg(rgb(palette::bg_rail()))
                                        .text_size(px(10.))
                                        .text_color(rgb(palette::text_muted()))
                                        .child(detail.category.clone()),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_dim()))
                                .child(if crate::i18n::is_en() {
                                    format!(
                                        "{} · {} members · owner {}",
                                        detail.tags.join(" · "),
                                        detail.members,
                                        detail.owner_name
                                    )
                                } else {
                                    format!(
                                        "{} · {} 名成员 · 所有者 {}",
                                        detail.tags.join(" · "),
                                        detail.members,
                                        detail.owner_name
                                    )
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(palette::text_secondary()))
                                .child(detail.description.clone()),
                        ),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .child(
                            div()
                                .h(px(28.))
                                .px_3()
                                .flex()
                                .items_center()
                                .rounded(px(4.))
                                .bg(rgb(palette::accent()))
                                .text_size(px(11.))
                                .text_color(rgb(palette::WHITE))
                                .id("discover-detail-join")
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    if !joined {
                                        this.close_discover_detail(cx);
                                        this.join_recommended_server(
                                            server_id.clone(),
                                            server_name.clone(),
                                            window,
                                            cx,
                                        );
                                    }
                                }))
                                .child(crate::i18n::t(if joined {
                                    "已加入"
                                } else {
                                    "加入服务器"
                                })),
                        )
                        .child(
                            div()
                                .h(px(28.))
                                .px_3()
                                .flex()
                                .items_center()
                                .rounded(px(4.))
                                .bg(rgb(palette::bg_rail()))
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_secondary()))
                                .id("discover-detail-close")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.close_discover_detail(cx);
                                }))
                                .child(crate::i18n::t("关闭")),
                        ),
                ),
        )
        .child(
            v_flex()
                .gap_1()
                .child(
                    div()
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::text_secondary()))
                        .child(crate::i18n::t("频道预览")),
                )
                .child(channels),
        )
        .when(!detail.preview_members.is_empty(), |el| {
            let mut members = h_flex().flex_wrap().gap_2();
            for member in &detail.preview_members {
                members = members.child(
                    h_flex()
                        .gap_1()
                        .items_center()
                        .px_2()
                        .h(px(22.))
                        .rounded_full()
                        .bg(rgb(palette::bg_rail()))
                        .child(
                            div()
                                .w(px(8.))
                                .h(px(8.))
                                .rounded_full()
                                .bg(rgb(member.color)),
                        )
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_secondary()))
                                .child(if member.bot {
                                    format!("{} [BOT]", member.name)
                                } else {
                                    member.name.clone()
                                }),
                        ),
                );
            }
            el.child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::text_secondary()))
                            .child(if crate::i18n::is_en() {
                            format!("Member preview ({})", detail.members)
                        } else {
                            format!("成员预览（{} 人）", detail.members)
                        }),
                    )
                    .child(members),
            )
        })
        .when(detail.preview_channel.is_some(), |el| {
            let channel_name = detail
                .preview_channel
                .as_ref()
                .map(|(_, name)| name.clone())
                .unwrap_or_default();
            let mut messages = v_flex().gap_1();
            if detail.preview_messages.is_empty() {
                messages = messages.child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_dim()))
                        .child(crate::i18n::t("暂时没有可试读的消息")),
                );
            }
            for message in &detail.preview_messages {
                messages = messages.child(
                    h_flex()
                        .gap_2()
                        .items_start()
                        .px_2()
                        .py_1()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_rail()))
                        .child(
                            div()
                                .w(px(6.))
                                .h(px(6.))
                                .mt(px(5.))
                                .rounded_full()
                                .bg(rgb(message.color)),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_0()
                                .child(
                                    div()
                                        .text_size(px(10.))
                                        .text_color(rgb(palette::text_primary()))
                                        .child(message.author.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.))
                                        .text_color(rgb(palette::text_secondary()))
                                        .child(message.content.clone()),
                                ),
                        ),
                );
            }
            el.child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::text_secondary()))
                            .child(if crate::i18n::is_en() {
                            format!("#{channel_name} · recent message preview")
                        } else {
                            format!("#{channel_name} · 试读最近消息")
                        }),
                    )
                    .child(messages),
            )
        })
        .when(!detail.rules.is_empty(), |el| {
            el.child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::text_secondary()))
                            .child(if detail.welcome_headline.is_empty() {
                                crate::i18n::t("服务器规则").to_string()
                            } else {
                                detail.welcome_headline.clone()
                            }),
                    )
                    .when(!detail.welcome_description.is_empty(), |el| {
                        el.child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_muted()))
                                .child(detail.welcome_description.clone()),
                        )
                    })
                    .child(rules),
            )
        })
}

fn recommended_row(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let mut row = h_flex().flex_wrap().gap_3();
    for (index, entry) in app.discover_recommended.iter().enumerate() {
        let joined = entry.joined
            || app.servers.iter().any(|server| server.name == entry.name);
        let server_id = entry.id.clone();
        let server_name = entry.name.clone();
        row = row.child(
            v_flex()
                .w(px(232.))
                .p_3()
                .gap_2()
                .rounded(px(8.))
                .bg(rgb(palette::bg_sidebar()))
                .border_1()
                .border_color(rgb(palette::bg_divider()))
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(crate::ui::server_icon(
                            app,
                            &entry.icon_url,
                            &entry.badge,
                            entry.color,
                            px(32.),
                            cx,
                        ))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_0()
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(12.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette::text_primary()))
                                        .child(entry.name.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(9.))
                                        .text_color(rgb(palette::text_dim()))
                                        .child(if crate::i18n::is_en() {
                                        format!("{} members", entry.members)
                                    } else {
                                        format!("{} 名成员", entry.members)
                                    }),
                                ),
                        ),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(palette::accent()))
                        .child(entry.reason.clone()),
                )
                .child(
                    div()
                        .h(px(24.))
                        .px_2()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.))
                        .bg(rgb(if joined {
                            palette::bg_rail()
                        } else {
                            palette::accent()
                        }))
                        .text_size(px(10.))
                        .text_color(rgb(if joined {
                            palette::text_dim()
                        } else {
                            palette::WHITE
                        }))
                        .id(format!("discover-recommended-join-{index}"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            if !joined {
                                this.join_recommended_server(
                                    server_id.clone(),
                                    server_name.clone(),
                                    window,
                                    cx,
                                );
                            }
                        }))
                        .child(crate::i18n::t(if joined { "已加入" } else { "加入" })),
                ),
        );
    }
    row
}

/// 单张服务器卡片：徽标、名称、分类、简介、成员数与加入按钮。
fn card(
    index: usize,
    entry: &crate::data::DiscoverServer,
    app: &DiscordApp,
    cx: &mut Context<DiscordApp>,
) -> Div {
    let joined = entry.joined || app.servers.iter().any(|server| server.name == entry.name);
    let detail_id = entry.id.clone();

    h_flex()
        .w(px(252.))
        .p(px(16.))
        .gap_3()
        .items_start()
        .rounded(px(10.))
        .bg(rgb(palette::bg_sidebar()))
        .border_1()
        .border_color(rgb(palette::bg_divider()))
        .hover(|el| el.border_color(rgb(palette::border_default())))
        .child(crate::ui::server_icon(
            app,
            &entry.icon_url,
            &entry.badge,
            entry.color,
            px(44.),
            cx,
        ))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::text_primary()))
                                .child(entry.name.clone()),
                        )
                        .child(
                            div()
                                .px_2()
                                .h(px(18.))
                                .flex()
                                .items_center()
                                .rounded_full()
                                .bg(rgb(palette::bg_rail()))
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_muted()))
                                .child(entry.category),
                        ),
                )
                .child(
                    div()
                        .h(px(34.))
                        .overflow_hidden()
                        .text_size(px(12.))
                        .line_height(px(17.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(entry.description.clone()),
                )
                .when(!entry.tags.is_empty(), |el| {
                    el.child(
                        div()
                            .truncate()
                            .text_size(px(10.))
                            .text_color(rgb(palette::text_dim()))
                            .child(entry.tags.join(" · ")),
                    )
                })
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .gap_2()
                        .child(
                            h_flex()
                                .gap_1()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_dim()))
                                .child(ico(IconName::Users, Size::XSmall))
                                .child(if crate::i18n::is_en() {
                                format!("{} people", entry.members)
                            } else {
                                format!("{} 人", entry.members)
                            }),
                        )
                        .child(
                            h_flex()
                                .w(px(26.))
                                .h(px(26.))
                                .items_center()
                                .justify_center()
                                .rounded(px(4.))
                                .text_color(rgb(if app.discover_favorites.contains(&entry.id) {
                                    palette::accent()
                                } else {
                                    palette::text_dim()
                                }))
                                .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                                .id(format!("discover-favorite-{index}"))
                                .on_click(cx.listener({
                                    let favorite_id = entry.id.clone();
                                    move |this, _, _, cx| {
                                        this.toggle_discover_favorite(
                                            favorite_id.clone(),
                                            cx,
                                        );
                                    }
                                }))
                                .child(ico(
                                    if app.discover_favorites.contains(&entry.id) {
                                        IconName::StarFill
                                    } else {
                                        IconName::Star
                                    },
                                    Size::XSmall,
                                )),
                        )
                        .child(
                            h_flex()
                                .h(px(26.))
                                .px_2()
                                .gap_1()
                                .items_center()
                                .rounded(px(4.))
                                .bg(rgb(palette::bg_rail()))
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_secondary()))
                                .id(format!("discover-detail-{index}"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.open_discover_detail(detail_id.clone(), cx);
                                }))
                                .child(crate::i18n::t("预览")),
                        )
                        .child(
                            h_flex()
                                .h(px(26.))
                                .px_3()
                                .gap_1()
                                .items_center()
                                .rounded(px(4.))
                                .bg(if joined {
                                    rgb(palette::bg_rail())
                                } else {
                                    rgb(palette::accent())
                                })
                                .text_size(px(12.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(if joined {
                                    rgb(palette::text_secondary())
                                } else {
                                    rgb(palette::WHITE)
                                })
                                .hover(|el| el.bg(rgb(if joined {
                                    palette::bg_channel_hover()
                                } else {
                                    palette::accent_hover()
                                })))
                                .child(ico(
                                    if joined {
                                        IconName::Check
                                    } else {
                                        IconName::Plus
                                    },
                                    Size::XSmall,
                                ))
                                .child(crate::i18n::t(if joined {
                                    "已加入"
                                } else {
                                    "加入"
                                }))
                                .id(format!("discover-join-{index}"))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.begin_discover_join(index, window, cx);
                                })),
                        ),
                ),
        )
}
