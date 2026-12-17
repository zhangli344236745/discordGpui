//! 成员审核备注浮层：仅对具备审核权限的成员可见，记录处理上下文。
//! 遮罩与卡片是兄弟节点，点卡片内输入框不会关闭。

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::theme::palette;
use crate::ui::{filter_chip, ico};

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

fn short_time(value: &str) -> String {
    value
        .get(0..16)
        .map(|text| text.replace('T', " "))
        .unwrap_or_else(|| value.to_string())
}

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    if !app.show_member_notes {
        return div().into_any_element();
    }
    let target = app.member_notes_target.clone();
    let query = app.member_notes_query.trim().to_lowercase();
    let scope = app.member_notes_scope;
    let filtered: Vec<&crate::data::MemberNote> = app
        .member_notes
        .iter()
        .filter(|note| {
            let in_scope = match scope {
                "archived" => note.archived,
                "all" => true,
                _ => !note.archived,
            };
            in_scope
                && (query.is_empty()
                    || note.content.to_lowercase().contains(&query)
                    || note.author_name.to_lowercase().contains(&query))
        })
        .collect();
    let count = filtered.len();
    let filters_active = app.member_notes_author.is_some() || app.member_notes_days.is_some();
    let mut authors: Vec<(String, String)> = Vec::new();
    for note in &app.member_notes {
        if !authors
            .iter()
            .any(|(author_id, _)| author_id == &note.author_id)
        {
            authors.push((note.author_id.clone(), note.author_name.clone()));
        }
    }

    let mut list = v_flex()
        .w_full()
        .gap_2()
        .max_h(px(320.))
        .id("member-notes-list")
        .overflow_y_scroll();
    if app.member_notes_loading {
        list = list.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::text_muted()))
                .child(crate::i18n::t("正在加载审核备注…")),
        );
    } else if app.member_notes.is_empty() {
        list = list.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::text_dim()))
                .child(if filters_active || !query.is_empty() {
                    crate::i18n::t("没有匹配的备注")
                } else {
                    crate::i18n::t("暂无审核备注")
                }),
        );
    } else if filtered.is_empty() {
        list = list.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("没有匹配的备注")),
        );
    }
    for (index, note) in filtered.iter().enumerate() {
        let note_id = note.id.clone();
        list = list.child(
            v_flex()
                .w_full()
                .gap_1()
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
                            h_flex()
                                .min_w_0()
                                .items_center()
                                .gap_1()
                                .child(
                                    div()
                                        .w(px(8.))
                                        .h(px(8.))
                                        .flex_shrink_0()
                                        .rounded_full()
                                        .bg(rgb(note.author_color)),
                                )
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(12.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette::text_primary()))
                                        .child(note.author_name.clone()),
                                ),
                        )
                        .child(
                            h_flex()
                                .flex_shrink_0()
                                .items_center()
                                .gap_1()
                                .when(note.archived, |el| {
                                    el.child(
                                        div()
                                            .px_1()
                                            .py(px(1.))
                                            .rounded(px(3.))
                                            .bg(rgb(palette::bg_channel_hover()))
                                            .text_size(px(10.))
                                            .text_color(rgb(palette::text_muted()))
                                            .child(crate::i18n::t("已归档")),
                                    )
                                })
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .text_color(rgb(palette::text_dim()))
                                        .child(short_time(&note.created_at)),
                                )
                                .when(note.can_delete, |el| {
                                    let archived = note.archived;
                                    let archive_id = note_id.clone();
                                    el.child(filter_chip(
                                        crate::i18n::t(if archived {
                                            "恢复备注"
                                        } else {
                                            "归档"
                                        }),
                                        false,
                                        format!("member-note-archive-{index}"),
                                        Box::new(move |this, _, cx| {
                                            this.set_member_note_archived(
                                                archive_id.clone(),
                                                !archived,
                                                cx,
                                            )
                                        }),
                                        cx,
                                    ))
                                    .child(filter_chip(
                                        crate::i18n::t("删除"),
                                        false,
                                        format!("member-note-delete-{index}"),
                                        Box::new(move |this, _, cx| {
                                            this.delete_member_note(note_id.clone(), cx)
                                        }),
                                        cx,
                                    ))
                                }),
                        ),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(note.content.clone()),
                ),
        );
    }

    let mut card = v_flex()
        .absolute()
        .left(px(320.))
        .top(px(92.))
        .w(px(460.))
        .gap_3()
        .p_4()
        .rounded(px(8.))
        .bg(rgb(palette::bg_footer()))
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
                                .text_size(px(15.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::text_primary()))
                                .child(format!(
                                    "{} · {}",
                                    crate::i18n::t("审核备注"),
                                    target
                                )),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_muted()))
                                .child(format!(
                                    "{} · {}",
                                    crate::i18n::t("仅具备审核权限的成员可见"),
                                    if crate::i18n::is_en() {
                                        format!("{count} notes")
                                    } else {
                                        format!("{count} 条")
                                    }
                                )),
                        ),
                )
                .child(
                    div()
                        .w(px(28.))
                        .h(px(28.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.))
                        .text_color(rgb(palette::text_secondary()))
                        .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                        .child(ico(IconName::X, Size::Small))
                        .id("member-notes-close")
                        .on_click(cx.listener(|this, _, _, cx| this.close_member_notes(cx))),
                ),
        )
        .child(
            h_flex()
                .w_full()
                .flex_wrap()
                .items_center()
                .gap_1()
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_dim()))
                        .child(crate::i18n::t("状态")),
                )
                .child(filter_chip(
                    crate::i18n::t("未归档"),
                    scope == "active",
                    "member-notes-scope-active",
                    Box::new(|this, _, cx| this.set_member_notes_scope("active", cx)),
                    cx,
                ))
                .child(filter_chip(
                    crate::i18n::t("已归档"),
                    scope == "archived",
                    "member-notes-scope-archived",
                    Box::new(|this, _, cx| this.set_member_notes_scope("archived", cx)),
                    cx,
                ))
                .child(filter_chip(
                    crate::i18n::t("全部"),
                    scope == "all",
                    "member-notes-scope-all",
                    Box::new(|this, _, cx| this.set_member_notes_scope("all", cx)),
                    cx,
                )),
        )
        .when(!authors.is_empty(), |el| {
            let mut row = h_flex()
                .w_full()
                .flex_wrap()
                .items_center()
                .gap_1()
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_dim()))
                        .child(crate::i18n::t("作者")),
                )
                .child(filter_chip(
                    crate::i18n::t("全部作者"),
                    app.member_notes_author.is_none(),
                    "member-notes-author-all",
                    Box::new(|this, _, cx| this.set_member_notes_author(None, cx)),
                    cx,
                ));
            for (index, (author_id, name)) in authors.into_iter().enumerate() {
                let selected = app.member_notes_author.as_deref() == Some(author_id.as_str());
                row = row.child(filter_chip(
                    name,
                    selected,
                    format!("member-notes-author-{index}"),
                    Box::new(move |this, _, cx| {
                        this.set_member_notes_author(Some(author_id.clone()), cx)
                    }),
                    cx,
                ));
            }
            el.child(row)
        })
        .child(
            h_flex()
                .w_full()
                .flex_wrap()
                .items_center()
                .gap_1()
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_dim()))
                        .child(crate::i18n::t("时间")),
                )
                .child(filter_chip(
                    crate::i18n::t("全部时间"),
                    app.member_notes_days.is_none(),
                    "member-notes-days-all",
                    Box::new(|this, _, cx| this.set_member_notes_days(None, cx)),
                    cx,
                ))
                .child(filter_chip(
                    crate::i18n::t("最近 24 小时"),
                    app.member_notes_days == Some(1),
                    "member-notes-days-1",
                    Box::new(|this, _, cx| this.set_member_notes_days(Some(1), cx)),
                    cx,
                ))
                .child(filter_chip(
                    crate::i18n::t("最近 7 天"),
                    app.member_notes_days == Some(7),
                    "member-notes-days-7",
                    Box::new(|this, _, cx| this.set_member_notes_days(Some(7), cx)),
                    cx,
                ))
                .child(filter_chip(
                    crate::i18n::t("最近 30 天"),
                    app.member_notes_days == Some(30),
                    "member-notes-days-30",
                    Box::new(|this, _, cx| this.set_member_notes_days(Some(30), cx)),
                    cx,
                )),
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
                        .child(<Input as Sizable>::with_size(
                            Input::new(&app.member_notes_search),
                            Size::Small,
                        )
                        .w_full()),
                )
                .child(filter_chip(
                    crate::i18n::t("复制 CSV"),
                    false,
                    "member-notes-copy",
                    Box::new(|this, _, cx| this.copy_member_notes_csv(cx)),
                    cx,
                )),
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
                        .child(<Input as Sizable>::with_size(
                            Input::new(&app.member_note_input),
                            Size::Small,
                        )
                        .w_full()),
                )
                .child(filter_chip(
                    crate::i18n::t("添加备注"),
                    false,
                    "member-note-add",
                    Box::new(|this, window, cx| this.add_member_note(window, cx)),
                    cx,
                )),
        );

    if let Some(notice) = &app.member_notes_notice {
        card = card.child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::danger()))
                .child(notice.clone()),
        );
    }
    if let Some(info) = &app.member_notes_info {
        card = card.child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::accent()))
                .child(info.clone()),
        );
    }
    card = card.child(list);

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
                .id("member-notes-backdrop")
                .on_click(cx.listener(|this, _, _, cx| this.close_member_notes(cx))),
        )
        .child(card)
        .into_any_element()
}
