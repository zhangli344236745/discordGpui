use gpui_kit::*;

use crate::app::{DiscordApp, SearchScope};
use crate::ui::theme::palette;
use crate::ui::{avatar, ico};

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

/// 范围筛选：唯一数据源，app 与视图都只读这一份。
const SCOPES: [(SearchScope, &str); 4] = [
    (SearchScope::CurrentServer, "当前服务器"),
    (SearchScope::AllServers, "全部服务器"),
    (SearchScope::Dm, "私信"),
    (SearchScope::Everything, "全部"),
];

/// 搜索中心：替换聊天主区域，跨频道 / 私信展示命中结果，点击即跳转。
pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let query = app.search_center_query.trim().to_string();

    let header = h_flex()
        .h(px(48.))
        .flex_shrink_0()
        .px_4()
        .gap_2()
        .items_center()
        .border_b_1()
        .border_color(rgb(palette::bg_header_border()))
        .child(ico(IconName::Search, Size::Medium).text_color(rgb(palette::text_dim())))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette::text_primary()))
                .child(crate::i18n::t("搜索")),
        )
        .child(
            div()
                .flex_1()
                .text_size(px(11.5))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("跨频道与私信查找历史消息")),
        )
        .child(crate::ui::close_button(
            "search-center-close",
            Box::new(|this, _, cx| this.close_search_center(cx)),
            cx,
        ));

    // 搜索框 + 范围 chips。
    let mut chips = h_flex().gap_2().flex_wrap();
    for (scope, label) in SCOPES {
        let active = app.search_scope == scope;
        chips = chips.child(crate::ui::filter_chip(
            label,
            active,
            format!("search-scope-{label}"),
            Box::new(move |this, _, cx| this.set_search_scope(scope, cx)),
            cx,
        ));
    }

    // 已应用的高级过滤条件：点标签即从搜索词里移除该条件并重跑。
    let mut filter_row = div();
    let filter_chips = app.search_filters.chips();
    if !filter_chips.is_empty() {
        let mut row = h_flex().gap_2().flex_wrap().items_center();
        row = row.child(
            div()
                .text_size(px(10.5))
                .text_color(rgb(palette::text_muted()))
                .child(crate::i18n::t("已应用")),
        );
        for (index, chip) in filter_chips.iter().enumerate() {
            let token = chip.clone();
            row = row.child(
                div()
                    .px_2()
                    .py_0p5()
                    .rounded(px(4.))
                    .bg(rgb(palette::bg_channel_hover()))
                    .text_size(px(10.5))
                    .text_color(rgb(palette::text_link()))
                    .hover(|el| el.underline())
                    .child(chip.clone())
                    .id(format!("search-filter-{index}"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.remove_search_filter(&token, window, cx);
                    })),
            );
        }
        row = row.child(
            div()
                .px_2()
                .py_0p5()
                .rounded(px(4.))
                .bg(rgb(palette::bg_rail()))
                .text_size(px(10.5))
                .text_color(rgb(palette::text_secondary()))
                .hover(|el| {
                    el.bg(rgb(palette::bg_channel_hover()))
                        .text_color(rgb(palette::text_primary()))
                })
                .child(crate::i18n::t("清除全部"))
                .id("search-filters-clear")
                .on_click(cx.listener(|this, _, window, cx| {
                    this.clear_search_filters(window, cx);
                })),
        );
        filter_row = row;
    }

    let search_bar = v_flex()
        .flex_shrink_0()
        .px_4()
        .py_3()
        .gap_3()
        .border_b_1()
        .border_color(rgb(palette::bg_header_border()))
        .child(
            h_flex()
                .h(px(40.))
                .px_3()
                .gap_2()
                .rounded(px(8.))
                .bg(rgb(palette::bg_composer()))
                .items_center()
                .child(ico(IconName::Search, Size::Small).text_color(rgb(palette::text_dim())))
                .child(
                    <Input as Sizable>::with_size(Input::new(&app.search_center_input), Size::Large)
                        .flex_1(),
                )
                .when(!query.is_empty(), |el| {
                    el.child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(palette::text_dim()))
                            .child(if crate::i18n::is_en() {
                                format!("{} results", app.search_results.len())
                            } else {
                                format!("{} 条结果", app.search_results.len())
                            }),
                    )
                }),
        )
        .child(chips)
        .child(filter_row);

    let mut body = v_flex()
        .flex_1()
        .min_h_0()
        .id("search-center-scroll")
        .overflow_y_scroll()
        .py_2();

    if query.is_empty() {
        let quick_filters = [
            ("有图片", "has:image"),
            ("有附件", "has:attachment"),
            ("有链接", "has:link"),
            ("有回应", "has:reaction"),
            ("已编辑", "has:edited"),
            ("置顶", "pinned:true"),
            ("今天", "after:today"),
        ];
        let mut quick_row = h_flex().gap_1().flex_wrap();
        for (label, token) in quick_filters {
            quick_row = quick_row.child(
                div()
                    .px_2()
                    .py_1()
                    .rounded(px(4.))
                    .bg(rgb(palette::bg_rail()))
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_secondary()))
                    .hover(|el| {
                        el.bg(rgb(palette::bg_channel_hover()))
                            .text_color(rgb(palette::text_primary()))
                    })
                    .child(crate::i18n::t(label))
                    .id(format!("search-quick-{token}"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.apply_search_token(token, window, cx);
                    })),
            );
        }
        body = body.child(
            v_flex()
                .mx_3()
                .mb_3()
                .gap_2()
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_muted()))
                        .child(crate::i18n::t("快捷筛选")),
                )
                .child(quick_row),
        );
        if !app.recent_searches.is_empty() {
            let mut recent_row = h_flex().gap_1().flex_wrap();
            for (index, entry) in app.recent_searches.iter().enumerate() {
                let value = entry.clone();
                let remove_value = entry.clone();
                recent_row = recent_row.child(
                    h_flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_rail()))
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(
                            div()
                                .px_2()
                                .py_1()
                                .hover(|el| {
                                    el.bg(rgb(palette::bg_channel_hover()))
                                        .text_color(rgb(palette::text_primary()))
                                })
                                .child(entry.clone())
                                .id(format!("search-recent-{index}"))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.apply_recent_search(value.clone(), window, cx);
                                })),
                        )
                        .child(
                            div()
                                .px_1()
                                .py_1()
                                .text_color(rgb(palette::text_dim()))
                                .hover(|el| el.text_color(rgb(palette::danger())))
                                .child("×")
                                .id(format!("search-recent-remove-{index}"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.remove_recent_search(remove_value.clone(), cx);
                                })),
                        ),
                );
            }
            body = body.child(
                v_flex()
                    .mx_3()
                    .mb_2()
                    .gap_2()
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(palette::text_muted()))
                                    .child(crate::i18n::t("最近搜索")),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(palette::text_dim()))
                                    .hover(|el| {
                                        el.text_color(rgb(palette::text_primary()))
                                    })
                                    .child(crate::i18n::t("清空"))
                                    .id("search-recent-clear")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.clear_recent_searches(cx);
                                    })),
                            ),
                    )
                    .child(recent_row),
            );
        }
        body = body.child(
            v_flex()
                .h_full()
                .items_center()
                .justify_center()
                .gap_3()
                .child(
                    div()
                        .w(px(56.))
                        .h(px(56.))
                        .rounded_full()
                        .bg(rgb(palette::bg_welcome_icon()))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(ico(IconName::Search, Size::Medium)),
                )
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(crate::i18n::t("输入关键词开始搜索")),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(rgb(palette::text_muted()))
                        .child(crate::i18n::t("会同时匹配消息正文与发送者昵称")),
                )
                .child(
                    v_flex()
                        .mt_1()
                        .gap_0p5()
                        .items_center()
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_dim()))
                                .child(crate::i18n::t("高级过滤：from:作者  has:属性  in:#频道  mentions:成员  pinned:true  after:today  before:today  during:2026-12-01")),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(rgb(palette::text_dim()))
                                .child(
                                    "has 可用 image / file / sticker / gif / link / reaction / edited / mention / pinned",
                                ),
                        ),
                ),
        );
    } else if app.search_results.is_empty() {
        body = body.child(
            v_flex()
                .h_full()
                .items_center()
                .justify_center()
                .gap_2()
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(if crate::i18n::is_en() {
                            format!(
                                "No messages matching “{}”",
                                app.search_center_query
                            )
                        } else {
                            format!("没有找到匹配 “{}” 的消息", app.search_center_query)
                        }),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_dim()))
                        .child(crate::i18n::t("换个关键词、去掉已应用的过滤条件，或把范围切到「全部」")),
                ),
        );
    } else {
        for (index, hit) in app.search_results.iter().enumerate() {
            let letter = hit.author.chars().next().unwrap_or('?');
            let scope_label = hit.scope_label();
            let is_dm = hit.is_dm;

            body = body.child(
                h_flex()
                    .mx_3()
                    .mb_1()
                    .px_3()
                    .py_2()
                    .gap_3()
                    .items_start()
                    .rounded(px(6.))
                    .hover(|el| el.bg(rgb(palette::bg_message_hover())))
                    .child(avatar(letter, hit.color.into(), px(32.), false))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap(px(3.))
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        div()
                                            .text_size(px(13.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(palette::text_primary()))
                                            .child(hit.author),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(rgb(palette::text_dim()))
                                            .child(hit.time),
                                    )
                                    .child(
                                        div()
                                            .px_1p5()
                                            .rounded(px(3.))
                                            .bg(if is_dm {
                                                rgb(palette::bg_edit())
                                            } else {
                                                rgb(palette::bg_channel_hover())
                                            })
                                            .text_size(px(10.5))
                                            .text_color(rgb(palette::text_muted()))
                                            .child(scope_label),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .line_height(px(19.))
                                    .text_color(rgb(palette::text_message()))
                                    .child(highlight(&hit.text, &app.search_filters.text)),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(rgb(palette::text_dim()))
                            .child(crate::i18n::t("跳转")),
                    )
                    .id(format!("search-hit-{index}"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_search_hit(index, window, cx);
                    })),
            );
        }
        if app.search_has_more {
            body = body.child(
                h_flex().mx_3().my_2().justify_center().child(
                    div()
                        .px_3()
                        .py_1()
                        .rounded(px(6.))
                        .bg(rgb(palette::bg_channel_selected()))
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_secondary()))
                        .hover(|el| el.text_color(rgb(palette::text_primary())))
                        .id("search-load-more")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.load_more_search(cx);
                        }))
                        .child(if app.search_loading_more {
                            "加载中…"
                        } else {
                            "加载更多"
                        }),
                ),
            );
        }
    }

    v_flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .bg(rgb(palette::bg_chat()))
        .child(header)
        .child(search_bar)
        .child(body)
}

/// 把命中的片段用强调色标出：按关键词切分，命中段单独成一段。
fn highlight(text: &str, query: &str) -> Div {
    let mut line = h_flex().flex_wrap().items_center();
    let lowered = text.to_lowercase();
    let needle = query.to_lowercase();

    // 大小写转换可能改变字节长度（极少见字符），此时不做高亮，直接整段输出。
    if needle.is_empty() || lowered.len() != text.len() || !lowered.contains(&needle) {
        return line.child(text.to_string());
    }

    let mut cursor = 0usize;
    let mut from = 0usize;
    while let Some(offset) = lowered[from..].find(&needle) {
        let start = from + offset;
        let end = start + needle.len();
        if !text.is_char_boundary(start) || !text.is_char_boundary(end) {
            break;
        }
        if start > cursor {
            line = line.child(text[cursor..start].to_string());
        }
        line = line.child(
            div()
                .px_1()
                .rounded(px(3.))
                .bg(rgb(palette::bg_mention()))
                .text_color(rgb(palette::text_link()))
                .child(text[start..end].to_string()),
        );
        cursor = end;
        from = end;
        if from >= lowered.len() {
            break;
        }
    }

    if cursor < text.len() {
        line = line.child(text[cursor..].to_string());
    }
    line
}
