use gpui_kit::*;

use crate::app::{CallMode, DiscordApp};
use crate::data::{Attachment, DeliveryStatus, ForwardOrigin, Poll, ReplyRef, Sticker};
use crate::ui::theme::palette;
use crate::ui::{avatar, ico, chat::message_menu};

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Size, Sizable};
use gpui_kit::prelude::FluentBuilder as _;

/// 把消息文本渲染为可高亮 @提及的行内片段。
/// 已知用户的 `@名字` 显示为可点击链接，点击弹出资料卡；其余按普通文本渲染。
/// 从字符位置识别 http(s) 链接，返回链接与结束下标（不含尾部标点）。
fn url_at(chars: &[char], start: usize) -> Option<(String, usize)> {
    let window = &chars[start..];
    let prefix = if window.starts_with(&['h', 't', 't', 'p', 's', ':', '/', '/']) {
        8
    } else if window.starts_with(&['h', 't', 't', 'p', ':', '/', '/']) {
        7
    } else {
        return None;
    };
    let mut end = prefix;
    while end < window.len() {
        let ch = window[end];
        if ch.is_whitespace()
            || matches!(
                ch,
                '<' | '>' | '"' | '\'' | '，' | '。' | '；' | '！' | '？' | '）' | '】' | '、'
            )
        {
            break;
        }
        end += 1;
    }
    while end > prefix
        && matches!(
            window[end - 1],
            '.' | ',' | ';' | ':' | '!' | '?' | ')' | ']' | '，' | '。' | '；' | '！' | '？' | '）' | '】'
        )
    {
        end -= 1;
    }
    if end <= prefix + 2 {
        return None;
    }
    Some((window[..end].iter().collect(), start + end))
}

fn render_text(
    text: &str,
    app: &DiscordApp,
    cx: &mut Context<DiscordApp>,
    index: usize,
) -> Div {
    let mut line = h_flex().flex_wrap().items_center();
    let mut plain = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;

    let flush = |line: Div, plain: &mut String| -> Div {
        if plain.is_empty() {
            line
        } else {
            let chunk = std::mem::take(plain);
            line.child(chunk)
        }
    };

    while i < chars.len() {
        if chars[i] == '@' {
            // 读取 @ 之后的连续非空白、非标点字符作为提及名。
            let mut j = i + 1;
            while j < chars.len()
                && !chars[j].is_whitespace()
                && !matches!(chars[j], '，' | ',' | '。' | '.' | '！' | '!' | '？' | '?')
            {
                j += 1;
            }
            let token: String = chars[i + 1..j].iter().collect();
            if let Some(name) = app.resolve_mention(&token) {
                line = flush(line, &mut plain);
                let mention_id = format!("mention-{index}-{i}");
                line = line.child(
                    div()
                        .px_1()
                        .rounded(px(3.))
                        .bg(rgb(palette::bg_mention()))
                        .text_color(rgb(palette::text_link()))
                        .hover(|el| {
                            el.bg(rgb(palette::accent()))
                                .text_color(rgb(palette::WHITE))
                        })
                        .child(format!("@{name}"))
                        .id(mention_id)
                        .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                            let position = event.position();
                            let x: f32 = position.x.into();
                            let y: f32 = position.y.into();
                            this.toggle_profile_at(name, x, y, cx);
                            cx.notify();
                        })),
                );
                i = j;
                continue;
            }
        }
        if let Some((url, end)) = url_at(&chars, i) {
            line = flush(line, &mut plain);
            let target = url.clone();
            line = line.child(
                div()
                    .text_color(rgb(palette::text_link()))
                    .underline()
                    .child(url)
                    .id(format!("text-link-{index}-{i}"))
                    .on_click(move |_, _, _| {
                        open_external(&target);
                    }),
            );
            i = end;
            continue;
        }
        if chars[i] == ':' {
            let mut j = i + 1;
            while j < chars.len()
                && (chars[j].is_ascii_lowercase() || chars[j].is_ascii_digit() || chars[j] == '_')
            {
                j += 1;
            }
            if j > i + 1 && j < chars.len() && chars[j] == ':' {
                let name: String = chars[i + 1..j].iter().collect();
                if let Some(image) = app.custom_emoji_image(&name) {
                    line = flush(line, &mut plain);
                    line = line.child(
                        img(ImageSource::Render(image))
                            .w(px(22.))
                            .h(px(22.))
                            .rounded(px(3.)),
                    );
                    i = j + 1;
                    continue;
                }
            }
        }
        plain.push(chars[i]);
        i += 1;
    }

    flush(line, &mut plain)
}

/// 链接预览卡：站点名 + 标题 + 摘要 + 可选预览图；点击用系统浏览器打开。
fn link_preview_card(
    app: &DiscordApp,
    embed: &crate::data::LinkPreview,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    let url = embed.url.clone();
    let mut card = v_flex()
        .mt_1()
        .w(px(320.))
        .rounded(px(8.))
        .overflow_hidden()
        .border_1()
        .border_color(rgb(embed.color))
        .bg(rgb(palette::bg_sidebar()));
    if let Some(render) = app.ensure_image(&embed.image, cx) {
        card = card.child(
            img(ImageSource::Render(render))
                .w_full()
                .h(px(150.))
                .object_fit(ObjectFit::Cover),
        );
    }
    let title = if embed.title.is_empty() {
        embed.url.clone()
    } else {
        embed.title.clone()
    };
    let mut meta = v_flex()
        .p_3()
        .gap_1()
        .child(
            div()
                .text_size(px(10.5))
                .text_color(rgb(palette::text_dim()))
                .child(embed.site_name.clone()),
        )
        .child(
            div()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette::text_primary()))
                .truncate()
                .child(title),
        );
    if !embed.description.is_empty() {
        meta = meta.child(
            div()
                .text_size(px(12.))
                .line_height(px(17.))
                .text_color(rgb(palette::text_secondary()))
                .child(embed.description.clone()),
        );
    }
    meta = meta.child(
        div()
            .text_size(px(10.))
            .text_color(rgb(palette::text_dim()))
            .truncate()
            .child(embed.url.clone()),
    );
    card.child(meta)
        .id(format!("link-preview-{}", embed.url))
        .on_click(cx.listener(move |_, _, _, _| {
            open_external(&url);
        }))
}

/// 仅允许 http(s) 交给系统浏览器打开，避免把任意字符串当命令参数。
pub(crate) fn open_external(url: &str) {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return;
    }
    #[cfg(target_os = "macos")]
    let opener = "open";
    #[cfg(target_os = "linux")]
    let opener = "xdg-open";
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    let opener = "";
    if opener.is_empty() {
        return;
    }
    let _ = std::process::Command::new(opener).arg(url).spawn();
}

/// 贴纸卡片：Demo 用大号 emoji 字形代替真实贴纸图，底部带名称。
fn sticker_card(app: &DiscordApp, sticker: &Sticker) -> Div {
    let preview: AnyElement = if let Some(render) = app.emoji_images.get(&sticker.url) {
        img(ImageSource::Render(render.clone()))
            .w(px(120.))
            .h(px(120.))
            .object_fit(ObjectFit::Contain)
            .into_any_element()
    } else {
        div()
            .text_size(px(54.))
            .line_height(px(60.))
            .child(sticker.emoji)
            .into_any_element()
    };
    v_flex()
        .mt_1()
        .w(px(132.))
        .h(px(132.))
        .items_center()
        .justify_center()
        .gap_1()
        .rounded(px(10.))
        .bg(rgb(palette::bg_attachment_preview()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .child(preview)
        .child(
            div()
                .text_size(px(10.5))
                .text_color(rgb(palette::text_dim()))
                .child(sticker.label),
        )
}

/// GIF 卡片：色块 + emoji 字形模拟动图，右侧标题与 GIF 角标。
fn gif_card(app: &DiscordApp, gif: &crate::data::Gif) -> Div {
    let preview: AnyElement = if let Some(render) = app.emoji_images.get(&gif.url) {
        img(ImageSource::Render(render.clone()))
            .w(px(104.))
            .h(px(92.))
            .object_fit(ObjectFit::Contain)
            .into_any_element()
    } else {
        div()
            .text_size(px(40.))
            .line_height(px(44.))
            .child(gif.emoji)
            .into_any_element()
    };
    h_flex()
        .mt_1()
        .w(px(184.))
        .h(px(96.))
        .items_center()
        .justify_center()
        .gap_2()
        .rounded(px(8.))
        .bg(rgb(gif.color))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .child(preview)
        .child(
            v_flex()
                .gap_0p5()
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(palette::WHITE))
                        .child(gif.title),
                )
                .child(
                    div()
                        .text_size(px(9.5))
                        .text_color(rgb(palette::WHITE))
                        .child("GIF"),
                ),
        )
}

/// 投票卡片：问题标题 + 每个选项的进度条/票数/百分比 + 我的选择高亮。
/// 点选项投票或取消；作者是"你"且未结束时可点"结束投票"。
fn poll_card(
    poll: &Poll,
    index: usize,
    author: &'static str,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    let total = poll.total_votes();
    let leaders = poll.leading_options();
    let mine = poll.voted_options("你");

    let mut rows = v_flex().gap_1().mt_1();
    for (option_index, option) in poll.options.iter().enumerate() {
        let percent = poll.percent(option_index);
        let is_mine = mine.contains(&option_index);
        let is_leading = leaders.contains(&option_index) && !poll.closed;
        let votes = option.voters.len();
        let label = option.label.clone();

        rows = rows.child(
            div()
                .relative()
                .h(px(30.))
                .rounded(px(6.))
                .border_1()
                .border_color(if is_mine {
                    rgb(palette::accent())
                } else if is_leading {
                    rgb(palette::success())
                } else {
                    rgb(palette::border_default())
                })
                .bg(rgb(palette::bg_composer()))
                .overflow_hidden()
                .hover(|el| el.border_color(rgb(palette::text_dim())))
                // 进度条：绝对定位铺底，宽度按得票百分比。
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .w(relative(percent as f32 / 100.))
                        .bg(if is_mine {
                            rgb(palette::accent())
                        } else {
                            rgb(palette::bg_reaction_mine())
                        })
                        .opacity(0.28),
                )
                .child(
                    h_flex()
                        .relative()
                        .h_full()
                        .px_2()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .w(px(14.))
                                .h(px(14.))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded_full()
                                .border_1()
                                .border_color(if is_mine {
                                    rgb(palette::accent())
                                } else {
                                    rgb(palette::text_dim())
                                })
                                .when(is_mine, |el| {
                                    el.bg(rgb(palette::accent())).child(ico(
                                        IconName::Check,
                                        Size::XSmall,
                                    ))
                                }),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .flex_1()
                                .truncate()
                                .text_size(px(12.5))
                                .text_color(rgb(palette::text_message()))
                                .child(label),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_secondary()))
                                .child(if crate::i18n::is_en() {
                                    format!("{percent}% · {votes} votes")
                                } else {
                                    format!("{percent}% · {votes} 票")
                                }),
                        ),
                )
                .id(format!("poll-vote-{index}-{option_index}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.vote_poll(index, option_index, cx);
                })),
        );
    }

    let mut footer = h_flex().mt_1().gap_2().items_center().child(
        div()
            .text_size(px(10.5))
            .text_color(rgb(palette::text_dim()))
            .child(if crate::i18n::is_en() {
                format!(
                    "{total} votes · {}{}",
                    crate::i18n::t(if poll.multiple { "多选" } else { "单选" }),
                    if poll.closed { " · Ended" } else { "" },
                )
            } else {
                format!(
                    "{total} 人投票 · {}{}",
                    if poll.multiple { "多选" } else { "单选" },
                    if poll.closed { " · 已结束" } else { "" },
                )
            }),
    );

    if !poll.closed && author == "你" {
        footer = footer.child(
            div()
                .text_size(px(10.5))
                .text_color(rgb(palette::text_link()))
                .hover(|el| el.underline())
                .child(crate::i18n::t("结束投票"))
                .id(format!("poll-close-{index}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.close_poll(index, cx);
                })),
        );
    }

    v_flex()
        .mt_1()
        .w(px(320.))
        .max_w_full()
        .p_2()
        .rounded(px(8.))
        .bg(rgb(palette::bg_sidebar()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .text_color(rgb(palette::accent()))
                        .child(ico(IconName::ChartBar, Size::Small)),
                )
                .child(
                    div()
                        .min_w_0()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(poll.question.clone()),
                ),
        )
        .child(rows)
        .child(footer)
}

struct SeekDrag;

struct SeekGhost;

impl Render for SeekGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(2.)).h(px(2.)).bg(rgba(0x00000000))
    }
}

fn call_duration(seconds: u64) -> String {
    if crate::i18n::is_en() {
        if seconds < 60 {
            format!("{seconds}s")
        } else if seconds < 3600 {
            format!("{}m {}s", seconds / 60, seconds % 60)
        } else {
            format!("{}h {}m", seconds / 3600, seconds % 3600 / 60)
        }
    } else if seconds < 60 {
        format!("{seconds} 秒")
    } else if seconds < 3600 {
        format!("{} 分 {} 秒", seconds / 60, seconds % 60)
    } else {
        format!("{} 小时 {} 分", seconds / 3600, seconds % 3600 / 60)
    }
}

fn call_card(
    call: &crate::data::CallSummary,
    index: usize,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    let video = call.kind == "video";
    let title = crate::i18n::t(if video { "视频通话" } else { "语音通话" });
    let outcome = match call.outcome.as_str() {
        "declined" => crate::i18n::t("已拒绝"),
        "timeout" => crate::i18n::t("未接听"),
        _ => crate::i18n::t("已结束"),
    };
    let detail = if call.duration_secs > 0 {
        if crate::i18n::is_en() {
            format!("{outcome} · {} staying", call_duration(call.duration_secs))
        } else {
            format!("{outcome} · 停留 {}", call_duration(call.duration_secs))
        }
    } else {
        outcome.to_string()
    };
    let has_people = !call.participants.is_empty();
    let mut people = h_flex().flex_wrap().gap_1();
    if has_people {
        people = people.child(
            div()
                .text_size(px(10.5))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("参与者")),
        );
        for (offset, participant) in call.participants.iter().enumerate() {
            let name = participant.name.clone();
            let target = crate::data::persist::leak(name.clone());
            let label = if participant.duration_secs > 0 {
                format!(
                    "{} · {}",
                    participant.name,
                    call_duration(participant.duration_secs)
                )
            } else {
                participant.name.clone()
            };
            people = people.child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(palette::text_secondary()))
                    .hover(|el| {
                        el.underline().text_color(rgb(palette::text_primary()))
                    })
                    .id(format!("call-summary-person-{index}-{offset}"))
                    .child(label)
                    .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                        let position = event.position();
                        let x: f32 = position.x.into();
                        let y: f32 = position.y.into();
                        this.toggle_profile_at(target, x, y, cx);
                        cx.notify();
                    })),
            );
        }
    }
    let kind: &'static str = if video { "video" } else { "voice" };

    h_flex()
        .mt_1()
        .w(px(370.))
        .gap_3()
        .items_center()
        .px_3()
        .py_2()
        .rounded(px(8.))
        .bg(rgb(palette::bg_sidebar()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .child(
            div()
                .w(px(32.))
                .h(px(32.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(16.))
                .bg(rgb(palette::bg_rail()))
                .text_color(rgb(palette::accent()))
                .child(ico(
                    if video { IconName::Video } else { IconName::Phone },
                    Size::Small,
                )),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_0p5()
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::text_primary()))
                                .child(title),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(palette::text_dim()))
                                .child(detail),
                        ),
                )
                .when(has_people, |el| el.child(people)),
        )
        .child(
            h_flex()
                .h(px(28.))
                .px_3()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .bg(rgb(palette::accent()))
                .text_size(px(11.))
                .text_color(rgb(palette::WHITE))
                .hover(|el| el.bg(rgb(palette::accent_hover())))
                .id(format!("call-summary-{index}"))
                .child(crate::i18n::t("回拨"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.is_group() {
                        if this.group_call.is_some() {
                            this.join_group_call(cx);
                        } else {
                            this.start_group_call(kind, cx);
                        }
                    } else if let Some(friend) = this.active_dm.clone() {
                        let mode = if kind == "video" {
                            CallMode::Video
                        } else {
                            CallMode::Voice
                        };
                        this.start_dm_call(friend, mode, cx);
                    }
                })),
        )
}

fn voice_card(
    app: &DiscordApp,
    voice: &crate::data::VoiceMessage,
    message_id: &str,
    index: usize,
    cx: &mut Context<DiscordApp>,
) -> AnyElement {
    let key = if message_id.is_empty() {
        format!("index-{index}")
    } else {
        message_id.to_string()
    };
    let (active, playing, progress) = app
        .voice_playback
        .as_ref()
        .filter(|state| state.key == key)
        .map(|state| {
            let position = state.current_position_ms();
            (
                true,
                state.handle.is_some(),
                position as f32 / state.duration_ms.max(1) as f32,
            )
        })
        .unwrap_or((false, false, 0.0));
    let url = voice.url.clone();
    let duration_ms = voice.duration_ms;
    let playlist_key = key.clone();
    let playlist_url = url.clone();
    let playlist_seconds = voice.duration_ms / 1000;
    let playlist_label = if crate::i18n::is_en() {
        format!(
            "Voice {}:{:02}",
            playlist_seconds / 60,
            playlist_seconds % 60
        )
    } else {
        format!(
            "语音 {}:{:02}",
            playlist_seconds / 60,
            playlist_seconds % 60
        )
    };
    let keyboard_target = app.voice_keyboard_target.as_deref() == Some(key.as_str());
    let playback_key = key.clone();
    let rate_key = key.clone();
    let rate = app
        .voice_playback
        .as_ref()
        .filter(|state| state.key == key)
        .map(|state| state.rate)
        .unwrap_or(app.voice_playback_rate);
    let rate_text = crate::ui::sound::rate_label(rate);
    let transcript = voice.transcript.clone();
    let can_transcribe = !message_id.is_empty();
    let transcribing = app.voice_transcribing.iter().any(|id| id == message_id);
    let transcribe_id = message_id.to_string();
    let edit_transcribe_id = message_id.to_string();
    let tag_id = message_id.to_string();
    let total = voice.duration_ms / 1000;
    let label = format!("{}:{:02}", total / 60, total % 60);
    let seek_key = key.clone();
    let mut bars = h_flex()
        .flex_1()
        .gap_0p5()
        .items_end()
        .h(px(22.))
        .id(format!("voice-seek-{index}"))
        .on_drag(SeekDrag, |_drag, _offset, _window, cx| {
            cx.new(|_| SeekGhost)
        })
        .on_drag_move::<SeekDrag>(cx.listener(
            move |this, event: &DragMoveEvent<SeekDrag>, _window, cx| {
                let width: f32 = event.bounds.size.width.into();
                if width <= 0.0 {
                    return;
                }
                let offset: f32 =
                    (event.event.position.x - event.bounds.origin.x).into();
                this.seek_voice_playback(
                    &seek_key,
                    (offset / width).clamp(0.0, 1.0),
                    cx,
                );
            },
        ));
    let count = if voice.waveform.is_empty() {
        28
    } else {
        voice.waveform.len()
    };
    let passed = (progress * count as f32).floor() as usize;
    if voice.waveform.is_empty() {
        for index in 0..28 {
            bars = bars.child(
                div()
                    .w(px(2.))
                    .h(px(5.))
                    .rounded_full()
                    .bg(rgb(if index < passed {
                        palette::accent()
                    } else {
                        palette::text_dim()
                    })),
            );
        }
    } else {
        for (index, value) in voice.waveform.iter().enumerate() {
            bars = bars.child(
                div()
                    .w(px(2.))
                    .h(px(3. + (*value as f32 / 100.0) * 19.))
                    .rounded_full()
                    .bg(rgb(if index < passed {
                        palette::accent()
                    } else {
                        palette::text_secondary()
                    })),
            );
        }
    }
    let card = h_flex()
        .w(px(220.))
        .h(px(44.))
        .px_3()
        .gap_2()
        .items_center()
        .rounded(px(8.))
        .bg(rgb(palette::bg_sidebar()))
        .border_1()
        .border_color(rgb(if keyboard_target {
            palette::accent()
        } else {
            palette::border_default()
        }))
        .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
        .id(format!("voice-message-{index}"))
        .on_click(cx.listener(move |this, _, window, cx| {
            this.focus_voice_card(playback_key.clone(), window, cx);
            this.toggle_voice_playback(
                playback_key.clone(),
                url.clone(),
                duration_ms,
                cx,
            );
        }))
        .child(
            div()
                .w(px(28.))
                .h(px(28.))
                .rounded_full()
                .bg(rgb(palette::accent()))
                .flex()
                .items_center()
                .justify_center()
                .text_color(rgb(palette::WHITE))
                .child(ico(
                    if active && playing {
                        IconName::Square
                    } else {
                        IconName::Play
                    },
                    Size::XSmall,
                )),
        )
        .child(bars)
        .child(
            div()
                .text_size(px(11.))
                .text_color(rgb(palette::text_secondary()))
                .child(label),
        );

    let controls = h_flex()
        .gap_1()
        .items_center()
        .child(card)
        .child(
            div()
                .w(px(34.))
                .h(px(22.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .border_1()
                .border_color(rgb(palette::border_default()))
                .text_size(px(10.))
                .text_color(rgb(if (rate - 1.0).abs() < 0.001 {
                    palette::text_muted()
                } else {
                    palette::accent()
                }))
                .hover(|el| {
                    el.bg(rgb(palette::bg_channel_hover()))
                        .text_color(rgb(palette::text_primary()))
                })
                .child(rate_text)
                .id(format!("voice-rate-{index}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.cycle_voice_playback_rate(&rate_key, cx);
                })),
        )
        .when(can_transcribe, |el| {
            el.child(
                div()
                    .px_1()
                    .h(px(22.))
                    .flex()
                    .items_center()
                    .rounded(px(4.))
                    .border_1()
                    .border_color(rgb(palette::border_default()))
                    .text_size(px(10.))
                    .text_color(rgb(if transcribing {
                        palette::accent()
                    } else {
                        palette::text_muted()
                    }))
                    .hover(|el| {
                        el.bg(rgb(palette::bg_channel_hover()))
                            .text_color(rgb(palette::text_primary()))
                    })
                    .id(format!("voice-transcribe-{index}"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.request_voice_transcript(transcribe_id.clone(), cx);
                    }))
                    .child(if transcribing { "转写中" } else { "转写" }),
            )
        })
        .child(
            div()
                .w(px(26.))
                .h(px(26.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .text_color(rgb(palette::text_muted()))
                .hover(|el| {
                    el.bg(rgb(palette::bg_channel_hover()))
                        .text_color(rgb(palette::text_primary()))
                })
                .child(ico(IconName::BellPlus, Size::XSmall))
                .id(format!("voice-remind-{index}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_reminder(index, cx);
                })),
        )
        .when(can_transcribe, |el| {
            let toggle_id = tag_id.clone();
            el.child(
                div()
                    .w(px(26.))
                    .h(px(26.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.))
                    .text_color(rgb(palette::text_muted()))
                    .hover(|el| {
                        el.bg(rgb(palette::bg_channel_hover()))
                            .text_color(rgb(palette::text_primary()))
                    })
                    .child(ico(IconName::Tag, Size::XSmall))
                    .id(format!("voice-tag-open-{index}"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.voice_tag_target = if this.voice_tag_target.as_deref() == Some(&toggle_id) {
                            None
                        } else {
                            Some(toggle_id.clone())
                        };
                        cx.notify();
                    })),
            )
        })
        .child(
            div()
                .w(px(26.))
                .h(px(26.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .text_color(rgb(palette::text_muted()))
                .hover(|el| {
                    el.bg(rgb(palette::bg_channel_hover()))
                        .text_color(rgb(palette::text_primary()))
                })
                .child(ico(IconName::ListPlus, Size::XSmall))
                .id(format!("voice-playlist-{index}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.enqueue_voice_playlist(
                        playlist_key.clone(),
                        playlist_url.clone(),
                        duration_ms,
                        playlist_label.clone(),
                        cx,
                    );
                })),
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
                .hover(|el| {
                    el.bg(rgb(palette::bg_channel_hover()))
                        .text_color(rgb(palette::text_primary()))
                })
                .child(ico(IconName::Bookmark, Size::XSmall))
                .id(format!("voice-bookmark-{index}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.toggle_bookmark(index, cx);
                })),
        )
        .when(!transcript.is_empty() && can_transcribe, |el| {
            let edit_id = edit_transcribe_id.clone();
            let edit_text = transcript.clone();
            el.child(
                div()
                    .px_1()
                    .h(px(22.))
                    .flex()
                    .items_center()
                    .rounded(px(4.))
                    .border_1()
                    .border_color(rgb(palette::border_default()))
                    .text_size(px(10.))
                    .text_color(rgb(palette::text_muted()))
                    .hover(|el| {
                        el.bg(rgb(palette::bg_channel_hover()))
                            .text_color(rgb(palette::text_primary()))
                    })
                    .id(format!("voice-transcript-edit-{index}"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.begin_voice_transcript_edit(
                            edit_id.clone(),
                            edit_text.clone(),
                            window,
                            cx,
                        );
                    }))
                    .child(crate::i18n::t("编辑")),
            )
        })
        .child(
            div()
                .w(px(26.))
                .h(px(26.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .text_color(rgb(palette::text_muted()))
                .hover(|el| {
                    el.bg(rgb(palette::bg_channel_hover()))
                        .text_color(rgb(palette::text_primary()))
                })
                .child(ico(IconName::Download, Size::XSmall))
                .id(format!("voice-download-{index}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.download_voice_message(index, cx);
                })),
        );
    let mut tag_chips = h_flex().flex_wrap().gap_1();
    for tag in &voice.tags {
        tag_chips = tag_chips.child(
            div()
                .px_1()
                .h(px(18.))
                .flex()
                .items_center()
                .rounded_full()
                .bg(rgb(palette::bg_mention()))
                .text_size(px(9.))
                .text_color(rgb(palette::text_primary()))
                .child(format!("#{tag}")),
        );
    }
    let picker = if app.voice_tag_target.as_deref() == Some(message_id) {
        let mut row = h_flex().flex_wrap().gap_1();
        for tag in ["重要", "待办", "已解决", "参考"] {
            let selected = voice.tags.iter().any(|item| item == tag);
            let pick_id = tag_id.clone();
            let pick_tag = tag.to_string();
            let current = voice.tags.clone();
            row = row.child(
                div()
                    .px_2()
                    .h(px(20.))
                    .flex()
                    .items_center()
                    .rounded_full()
                    .bg(rgb(if selected {
                        palette::accent()
                    } else {
                        palette::bg_rail()
                    }))
                    .text_size(px(9.))
                    .text_color(rgb(if selected {
                        palette::WHITE
                    } else {
                        palette::text_secondary()
                    }))
                    .id(format!("voice-tag-{index}-{tag}"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.toggle_voice_tag(
                            pick_id.clone(),
                            pick_tag.clone(),
                            current.clone(),
                            cx,
                        );
                    }))
                    .child(tag),
            );
        }
        Some(row)
    } else {
        None
    };
    v_flex()
        .gap_1()
        .child(controls)
        .when(!voice.tags.is_empty(), |el| el.child(tag_chips))
        .when(picker.is_some(), |el| el.child(picker.unwrap()))
        .when(
            app.voice_transcript_target.as_deref() == Some(message_id),
            |el| {
                el.child(
                    h_flex()
                        .gap_1()
                        .items_center()
                        .child(
                            <gpui_kit::component::input::Input as gpui_kit::component::Sizable>::with_size(
                                gpui_kit::component::input::Input::new(&app.voice_transcript_input),
                                Size::Small,
                            )
                            .w(px(300.)),
                        )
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
                                .id(format!("voice-transcript-save-{index}"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.save_voice_transcript(cx);
                                }))
                                .child(crate::i18n::t("保存")),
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
                                .id(format!("voice-transcript-cancel-{index}"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.cancel_voice_transcript_edit(cx);
                                }))
                                .child(crate::i18n::t("取消")),
                        ),
                )
            },
        )
        .when(
            !transcript.is_empty()
                && app.voice_transcript_target.as_deref() != Some(message_id),
            |el| {
                el.child(
                    div()
                        .max_w(px(300.))
                        .text_size(px(12.))
                        .line_height(px(18.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(transcript.clone()),
                )
            },
        )
        .into_any_element()
}

/// 消息附件卡片：图片给缩略图占位块，其他文件给文件行；整卡点击打开大图/文件预览。
fn attachment_card(
    app: &DiscordApp,
    attachment: &Attachment,
    index: usize,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    let name = attachment.name.clone();
    let size = attachment.size;
    let preview = attachment.clone();
    let preview_id = format!("attachment-preview-{index}");
    let download = h_flex()
        .gap_1()
        .text_size(px(11.))
        .text_color(rgb(palette::text_muted()))
        .child(ico(IconName::Download, Size::XSmall))
        .child(size);
    let inline_preview: AnyElement = match if app.auto_preview_attachments {
        attachment
            .preview_url()
            .and_then(|url| app.ensure_image(url, cx))
    } else {
        None
    } {
        Some(render) => img(ImageSource::Render(render))
            .w_full()
            .h_full()
            .object_fit(ObjectFit::Cover)
            .into_any_element(),
        None => div()
            .text_color(rgb(palette::text_dim()))
            .child(ico(IconName::Image, Size::Large))
            .into_any_element(),
    };

    if attachment.is_image() {
        v_flex()
            .mt_1()
            .w(px(300.))
            .rounded(px(8.))
            .overflow_hidden()
            .bg(rgb(palette::bg_sidebar()))
            .border_1()
            .border_color(rgb(palette::border_default()))
            .child(
                div()
                    .w_full()
                    .h(px(150.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .bg(rgb(palette::bg_attachment_preview()))
                    .child(inline_preview),
            )
            .child(
                h_flex()
                    .w_full()
                    .px_3()
                    .py_2()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(px(12.5))
                            .text_color(rgb(palette::text_primary()))
                            .child(name),
                    )
                    .child(download),
            )
            .hover(|el| el.border_color(rgb(palette::accent())))
            .id(preview_id.clone())
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open_attachment_preview(preview.clone(), cx);
            }))
    } else {
        h_flex()
            .mt_1()
            .w(px(300.))
            .p_3()
            .gap_3()
            .rounded(px(8.))
            .bg(rgb(palette::bg_sidebar()))
            .border_1()
            .border_color(rgb(palette::border_default()))
            .child(
                div()
                    .w(px(34.))
                    .h(px(34.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.))
                    .bg(rgb(palette::bg_composer()))
                    .text_color(rgb(palette::text_secondary()))
                    .child(ico(IconName::FileText, Size::Small)),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_0p5()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(12.5))
                            .text_color(rgb(palette::text_primary()))
                            .child(name),
                    )
                    .child(download),
            )
            .hover(|el| el.border_color(rgb(palette::accent())))
            .id(preview_id)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open_attachment_preview(preview.clone(), cx);
            }))
    }
}

/// 未读分隔线：红色细线 + 居中「N 条新消息」胶囊，点击也能跳到最新。
fn unread_divider_row(count: usize, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let line = || div().h(px(1.)).flex_1().bg(rgb(palette::danger()));
    h_flex()
        .w_full()
        .px_4()
        .py_1()
        .gap_2()
        .items_center()
        .child(line())
        .child(
            div()
                .px_2()
                .py(px(2.))
                .rounded_full()
                .bg(rgb(palette::danger()))
                .text_color(rgb(palette::WHITE))
                .text_size(px(10.5))
                .font_weight(FontWeight::SEMIBOLD)
                .child(if crate::i18n::is_en() {
                    format!("{count} new messages · jump to latest")
                } else {
                    format!("{count} 条新消息 · 跳到最新")
                })
                .id("unread-divider-jump")
                .hover(|el| el.bg(rgb(palette::accent())))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.jump_to_latest(cx);
                })),
        )
        .child(line())
}

/// 右下角「未读定位」浮标：当前会话有未读时显示，点击跳到第一条未读。
fn unread_pill(count: usize, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    h_flex()
        .absolute()
        .bottom(px(40.))
        .right(px(20.))
        .h(px(32.))
        .px_3()
        .gap_2()
        .items_center()
        .rounded_full()
        .bg(rgb(palette::accent()))
        .text_color(rgb(palette::WHITE))
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .shadow_lg()
        .hover(|el| el.bg(rgb(palette::accent_hover())))
        .child(ico(IconName::Bell, Size::XSmall))
        .child(if crate::i18n::is_en() {
            format!("{count} unread · jump")
        } else {
            format!("{count} 条未读 · 定位")
        })
        .id("chat-jump-unread")
        .on_click(cx.listener(|this, _, _, cx| {
            this.scroll_to_first_unread(cx);
        }))
}

/// 右下角「回到最新」浮标：停在历史位置且没有未读时显示。
fn history_pill(cx: &mut Context<DiscordApp>) -> impl IntoElement {
    h_flex()
        .absolute()
        .bottom(px(40.))
        .right(px(20.))
        .h(px(32.))
        .px_3()
        .gap_2()
        .items_center()
        .rounded_full()
        .bg(rgb(palette::accent()))
        .text_color(rgb(palette::WHITE))
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .shadow_lg()
        .hover(|el| el.bg(rgb(palette::accent_hover())))
        .child(ico(IconName::ArrowDown, Size::XSmall))
        .child(crate::i18n::t("回到最新"))
        .id("chat-jump-latest")
        .on_click(cx.listener(|this, _, _, cx| {
            this.jump_to_latest(cx);
        }))
}

/// 转发来源提示：正文上方的小字「转发自 #频道」，点击跳回原会话。
fn forward_origin_row(
    origin: &ForwardOrigin,
    index: usize,
    cx: &mut Context<DiscordApp>,
) -> Div {
    let label = origin.label.clone();
    let target = origin.clone();

    h_flex()
        .gap_1()
        .items_center()
        .text_size(px(11.5))
        .text_color(rgb(palette::text_muted()))
        .child(ico(IconName::Forward, Size::XSmall))
        .child(
            div()
                .text_color(rgb(palette::text_link()))
                .hover(|el| el.underline())
                .child(if crate::i18n::is_en() {
                    format!("Forwarded from {label}")
                } else {
                    format!("转发自 {label}")
                })
                .id(format!("forward-origin-{index}-{label}"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.jump_to_origin(target.clone(), window, cx);
                })),
        )
}

/// 回复引用条：正文上方的「回复 @作者：摘要」，左侧竖线，点击跳回原消息。
fn reply_quote_row(
    reply: &ReplyRef,
    index: usize,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    let excerpt = reply.excerpt.clone();
    let author = reply.author;

    div()
        .mb_1()
        .pl_2()
        .border_l_2()
        .border_color(rgb(palette::border_default()))
        .child(
            h_flex()
                .gap_1()
                .items_center()
                .text_size(px(11.5))
                .child(ico(IconName::Reply, Size::XSmall))
                .child(
                    h_flex()
                        .gap_1()
                        .min_w_0()
                        .text_color(rgb(palette::text_link()))
                        .hover(|el| el.underline())
                        .child(if crate::i18n::is_en() {
                            format!("Replying to @{author}")
                        } else {
                            format!("回复 @{author}")
                        })
                        .child(
                            div()
                                .truncate()
                                .text_color(rgb(palette::text_muted()))
                                .child(excerpt.clone()),
                        )
                        .id(format!("reply-quote-{index}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.jump_to_reply(&excerpt, cx);
                        })),
                ),
        )
}

/// 话题回复数徽标：已有话题的消息显示「N 条回复 · 查看话题」。
fn thread_badge(
    count: usize,
    index: usize,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    h_flex()
        .mt_1()
        .gap_1()
        .items_center()
        .text_size(px(11.))
        .text_color(rgb(palette::text_link()))
        .hover(|el| el.underline())
        .child(ico(IconName::MessageSquare, Size::XSmall))
        .child(if crate::i18n::is_en() {
            format!("{count} replies · open thread")
        } else {
            format!("{count} 条回复 · 查看话题")
        })
        .id(format!("msg-thread-badge-{index}"))
        .on_click(cx.listener(move |this, _, window, cx| {
            this.toggle_thread(index, window, cx);
        }))
}

/// 自己消息底部的送达状态：已发送 / 已送达 / 已读 N 人；已读时可点开读者详情。
fn delivery_row(
    message: &crate::data::Message,
    index: usize,
    cx: &mut Context<DiscordApp>,
) -> AnyElement {
    if message.author != "你" {
        return div().into_any_element();
    }

    let readers = message.readers.len();
    let (icon, label) = match message.delivery {
        DeliveryStatus::Sending => (
            IconName::Loader,
            crate::i18n::t("发送中").to_string(),
        ),
        DeliveryStatus::Sent => (IconName::Check, crate::i18n::t("已发送").to_string()),
        DeliveryStatus::Delivered => (
            IconName::CheckCheck,
            crate::i18n::t("已送达").to_string(),
        ),
        DeliveryStatus::Failed => (
            IconName::TriangleAlert,
            crate::i18n::t("发送失败").to_string(),
        ),
        DeliveryStatus::Read => (
            IconName::CheckCheck,
            if readers > 0 {
                if crate::i18n::is_en() {
                    format!("Read by {readers}")
                } else {
                    format!("已读 {readers} 人")
                }
            } else {
                crate::i18n::t("已读").to_string()
            },
        ),
    };
    let row = h_flex()
        .mt_1()
        .gap_1()
        .items_center()
        .text_size(px(10.5))
        .text_color(if message.delivery == DeliveryStatus::Read {
            rgb(palette::text_link())
        } else {
            rgb(palette::text_dim())
        })
        .child(ico(icon, Size::XSmall))
        .child(label);

    if readers == 0 {
        return row.into_any_element();
    }

    row.hover(|el| el.underline())
        .id(format!("msg-delivery-{index}"))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                let x: f32 = event.position.x.into();
                let y: f32 = event.position.y.into();
                this.open_read_receipts(index, x, y, cx);
            }),
        )
        .into_any_element()
}

/// 转发成功提示条：显示在消息列表顶部，点 X 关闭。
fn notice_bar(notice: String, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    h_flex()
        .mx_4()
        .mt_2()
        .mb_1()
        .px_3()
        .h(px(32.))
        .gap_2()
        .items_center()
        .rounded(px(6.))
        .bg(rgb(palette::bg_sidebar()))
        .border_1()
        .border_color(rgb(palette::success()))
        .text_size(px(12.))
        .text_color(rgb(palette::text_secondary()))
        .child(ico(IconName::CircleCheck, Size::XSmall))
        .child(div().flex_1().child(notice))
        .child(
            div()
                .w(px(18.))
                .h(px(18.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(3.))
                .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                .child(ico(IconName::X, Size::XSmall))
                .id("forward-notice-close")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.dismiss_forward_notice(cx);
                })),
        )
}

/// 自动审核提示条：命中拦截 / 警告规则时显示在消息列表顶部，点 X 关闭。
fn automod_notice_bar(notice: String, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    h_flex()
        .mx_4()
        .mt_2()
        .mb_1()
        .px_3()
        .h(px(32.))
        .gap_2()
        .items_center()
        .rounded(px(6.))
        .bg(rgb(palette::bg_sidebar()))
        .border_1()
        .border_color(rgb(palette::danger()))
        .text_size(px(12.))
        .text_color(rgb(palette::text_primary()))
        .child(ico(IconName::ShieldAlert, Size::XSmall))
        .child(div().flex_1().child(notice))
        .child(
            div()
                .w(px(18.))
                .h(px(18.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(3.))
                .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                .child(ico(IconName::X, Size::XSmall))
                .id("automod-notice-close")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.dismiss_automod_notice(cx);
                })),
        )
}

/// 语音下载提示条：下载中 / 已保存 / 失败均在消息列表顶部反馈。
fn voice_download_notice_bar(
    notice: String,
    app: &DiscordApp,
    cx: &mut Context<DiscordApp>,
) -> impl IntoElement {
    h_flex()
        .mx_4()
        .mt_2()
        .mb_1()
        .px_3()
        .h(px(32.))
        .gap_2()
        .items_center()
        .rounded(px(6.))
        .bg(rgb(palette::bg_sidebar()))
        .border_1()
        .border_color(rgb(palette::accent()))
        .text_size(px(12.))
        .text_color(rgb(palette::text_secondary()))
        .child(ico(IconName::Download, Size::XSmall))
        .child(div().flex_1().child(notice))
        .when(app.voice_download.is_some(), |el| {
            let cancelling = app
                .voice_download
                .as_ref()
                .is_some_and(|state| {
                    state
                        .cancel
                        .load(std::sync::atomic::Ordering::Relaxed)
                });
            el.child(
                div()
                    .px_1()
                    .text_size(px(10.5))
                    .text_color(rgb(palette::danger()))
                    .hover(|el| el.text_color(rgb(palette::text_primary())))
                    .id("voice-download-cancel")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.cancel_voice_download(cx);
                    }))
                    .child(if cancelling { "取消中…" } else { "取消" }),
            )
        })
        .child(
            div()
                .w(px(18.))
                .h(px(18.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(3.))
                .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                .child(ico(IconName::X, Size::XSmall))
                .id("voice-download-notice-close")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.dismiss_voice_download_notice(cx);
                })),
        )
}

/// 聊天记录导出提示条：导出中 / 已保存 / 失败。
fn export_notice_bar(notice: String, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    h_flex()
        .mx_4()
        .mt_2()
        .mb_1()
        .px_3()
        .h(px(32.))
        .gap_2()
        .items_center()
        .rounded(px(6.))
        .bg(rgb(palette::bg_sidebar()))
        .border_1()
        .border_color(rgb(palette::accent()))
        .text_size(px(12.))
        .text_color(rgb(palette::text_secondary()))
        .child(ico(IconName::Download, Size::XSmall))
        .child(div().flex_1().child(notice))
        .child(
            div()
                .w(px(18.))
                .h(px(18.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(3.))
                .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                .child(ico(IconName::X, Size::XSmall))
                .id("export-notice-close")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.dismiss_export_notice(cx);
                })),
        )
}

/// 群组公告横幅：有公告时显示在消息列表顶部，点击打开群组信息。
fn group_announcement_banner(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    let Some(group) = app
        .active_group
        .as_ref()
        .and_then(|id| app.group_dms.iter().find(|group| &group.id == id))
    else {
        return div().into_any_element();
    };
    let text = group.announcement.trim();
    if text.is_empty() {
        return div().into_any_element();
    }
    h_flex()
        .mx_4()
        .mt_2()
        .mb_1()
        .px_3()
        .py_2()
        .gap_2()
        .items_start()
        .rounded(px(6.))
        .bg(rgb(palette::bg_sidebar()))
        .border_1()
        .border_color(rgb(palette::accent()))
        .cursor_pointer()
        .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
        .child(
            ico(IconName::Bell, Size::XSmall)
                .mt(px(1.))
                .text_color(rgb(palette::accent())),
        )
        .child(
            v_flex()
                .flex_1()
                .gap_0p5()
                .max_h(px(96.))
                .overflow_hidden()
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::accent()))
                        .child(crate::i18n::t("群公告")),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(rgb(palette::text_secondary()))
                        .child(text.to_string()),
                ),
        )
        .child(
            div()
                .text_size(px(10.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("查看")),
        )
        .id("group-announcement-banner")
        .on_click(cx.listener(|this, _, window, cx| {
            this.open_group_info(window, cx);
        }))
        .into_any_element()
}

/// 消息列表：搜索过滤、频道欢迎页、消息分组与表情回应。
/// 单条消息行：分组、未读分隔线与行间距都在这里处理，供虚拟列表按需构建。
fn message_row(
    app: &DiscordApp,
    cx: &mut Context<DiscordApp>,
    _window: &mut Window,
    index: usize,
    previous: Option<usize>,
) -> AnyElement {
    let messages = app.current_messages_slice();
    let Some(message) = messages.get(index) else {
        return div().into_any_element();
    };
    let divider = app.unread_divider();
    let same_author = previous
        .and_then(|prev| messages.get(prev))
        .is_some_and(|prev| prev.author == message.author);
    let mut wrap = v_flex();
    if let Some((at, count)) = divider
        && at == index
    {
        wrap = wrap.child(unread_divider_row(count, cx));
    }
    let grouped = message.grouped
        && same_author
        && index > 0
        && divider.is_none_or(|(at, _)| at != index);
    if !grouped {
        let gap = if app.compact_messages { px(4.) } else { px(16.) };
        wrap = wrap.child(div().h(gap));
    }
        let author_name = message.author;
        let avatar_view = if grouped {
            div().w(px(40.)).flex_shrink_0()
        } else {
            avatar(
                message.author.chars().next().unwrap_or('?'),
                message.color.into(),
                px(40.),
                false,
            )
        };

        let mut content = v_flex().flex_1().min_w_0().gap_1();
        if !grouped {
            content = content.child(
                h_flex()
                    .gap_2()
                    .items_end()
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(message.color)
                            .hover(|el| el.underline())
                            .child(message.author)
                            .id(format!("msg-author-{index}"))
                            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                                let position = event.position();
                                let x: f32 = position.x.into();
                                let y: f32 = position.y.into();
                                this.toggle_profile_at(author_name, x, y, cx);
                                cx.notify();
                            })),
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .items_center()
                            .when(message.is_bot, |el| {
                                el.child(
                                    div()
                                        .px_1()
                                        .h(px(14.))
                                        .flex()
                                        .items_center()
                                        .rounded(px(3.))
                                        .bg(rgb(palette::accent()))
                                        .text_color(rgb(palette::WHITE))
                                        .text_size(px(8.5))
                                        .font_weight(FontWeight::BOLD)
                                        .child("BOT"),
                                )
                            })
                            .when(!message.webhook_name.is_empty(), |el| {
                                el.child(
                                    div()
                                        .text_size(px(10.))
                                        .text_color(rgb(palette::text_dim()))
                                        .child(format!("via {}", message.webhook_name)),
                                )
                            }),
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .items_center()
                            .when(app.show_timestamps, |el| {
                                el.child(
                                    div()
                                        .text_size(px(11.))
                                        .text_color(rgb(palette::text_dim()))
                                        .child(message.time),
                                )
                            })
                            .when(message.is_edited(), |el| {
                                el.child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(rgb(palette::text_dim()))
                                        .hover(|el| {
                                            el.underline()
                                                .text_color(rgb(palette::text_link()))
                                        })
                                        .child(crate::i18n::t("（已编辑）"))
                                        .id(format!("msg-edited-{index}"))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                                let x: f32 = event.position.x.into();
                                                let y: f32 = event.position.y.into();
                                                this.open_edit_history(index, x, y, cx);
                                            }),
                                        ),
                                )
                            }),
                    ),
            );
        }

        if app.editing_message == Some(index) {
            content = content.child(
                v_flex()
                    .w_full()
                    .gap_2()
                    .child(
                        div()
                            .w_full()
                            .rounded(px(6.))
                            .bg(rgb(palette::bg_edit()))
                            .border_1()
                            .border_color(rgb(palette::accent()))
                            .child(
                                <Input as Sizable>::with_size(
                                    Input::new(&app.editor),
                                    Size::Small,
                                )
                                .w_full(),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .text_size(px(11.))
                            .child(
                                div()
                                    .text_color(rgb(palette::text_muted()))
                                    .child(crate::i18n::t("Enter 保存 · Esc 放弃")),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .justify_end()
                                    .text_color(rgb(palette::text_link()))
                                    .hover(|el| el.underline())
                                    .child(crate::i18n::t("取消"))
                                    .id(format!("edit-cancel-{index}"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.cancel_edit();
                                        cx.notify();
                                    })),
                            ),
                    ),
            );
        } else {
            if let Some(origin) = &message.forwarded {
                content = content.child(forward_origin_row(origin, index, cx));
            }
            if let Some(reply) = &message.reply_to {
                content = content.child(reply_quote_row(reply, index, cx));
            }
            let translation_key = crate::app::DiscordApp::translation_key(message);
            let translation_revealed = app.translation_revealed(message);
            if !message.text.is_empty()
                && message.call.is_none()
                && (!app.translation_hide_original
                    || message.translation.is_empty()
                    || translation_revealed)
            {
                content = content.child(
                    div()
                        .text_size(px(14.5))
                        .line_height(px(21.))
                        .text_color(rgb(palette::text_message()))
                        .child(render_text(&message.text, app, cx, index)),
                );
            }
            if !message.translation.is_empty() {
                content = content.child(
                    v_flex()
                        .mt_1()
                        .px_2()
                        .py_1()
                        .gap_0p5()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_sidebar()))
                        .border_l_2()
                        .border_color(rgb(palette::accent()))
                        .child(
                            h_flex()
                                .w_full()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(
                                    div()
                                        .text_size(px(10.))
                                        .text_color(rgb(palette::text_dim()))
                                        .child(if crate::i18n::is_en() {
                                            format!(
                                                "Translation · {}",
                                                message.translation_lang
                                            )
                                        } else {
                                            format!("译文 · {}", message.translation_lang)
                                        }),
                                )
                                .when(app.translation_hide_original, |el| {
                                    let key = translation_key.clone();
                                    el.child(crate::ui::filter_chip(
                                        if translation_revealed {
                                            crate::i18n::t("收起原文")
                                        } else {
                                            crate::i18n::t("查看原文")
                                        },
                                        translation_revealed,
                                        format!("translation-toggle-{index}"),
                                        Box::new(move |this, _, cx| {
                                            this.toggle_translation_reveal(key.clone(), cx)
                                        }),
                                        cx,
                                    ))
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(13.5))
                                .line_height(px(20.))
                                .text_color(rgb(palette::text_secondary()))
                                .child(message.translation.clone()),
                        ),
                );
            }
            if let Some(embed) = &message.link_preview {
                content = content.child(link_preview_card(app, embed, cx));
            }
            if let Some(call) = &message.call {
                content = content.child(call_card(call, index, cx));
            }
            if let Some(voice) = &message.voice {
                content = content.child(voice_card(app, voice, &message.id, index, cx));
            } else {
                let attachments: Vec<&Attachment> = if message.attachments.is_empty() {
                    message.attachment.iter().collect()
                } else {
                    message.attachments.iter().collect()
                };
                for (offset, attachment) in attachments.iter().enumerate() {
                    content = content.child(attachment_card(
                        app,
                        attachment,
                        index * 10 + offset,
                        cx,
                    ));
                }
            }
            if let Some(sticker) = &message.sticker {
                content = content.child(sticker_card(app, sticker));
            }
            if let Some(gif) = &message.gif {
                content = content.child(gif_card(app, gif));
            }
            if let Some(poll) = &message.poll {
                content = content.child(poll_card(poll, index, message.author, cx));
            }
        }

        if app.show_emoji && !message.reactions.is_empty() {
            let mut row = h_flex().gap_1().mt_1();
            for (reaction_index, reaction) in message.reactions.iter().enumerate() {
                let emoji = reaction.emoji;
                let count = reaction.count;
                let mine = reaction.mine;
                let id = format!("reaction-{index}-{reaction_index}");

                row = row.child(
                    h_flex()
                        .gap_1()
                        .h(px(24.))
                        .px_2()
                        .rounded(px(8.))
                        .bg(if mine {
                            rgb(palette::bg_reaction_mine())
                        } else {
                            rgb(palette::bg_sidebar())
                        })
                        .border_1()
                        .border_color(if mine {
                            rgb(palette::accent())
                        } else {
                            rgb(palette::border_default())
                        })
                        .text_size(px(12.))
                        .text_color(if mine {
                            rgb(palette::text_reaction_mine())
                        } else {
                            rgb(palette::text_secondary())
                        })
                        .hover(|el| el.border_color(rgb(palette::text_dim())))
                        .child(emoji)
                        .child(count.to_string())
                        .id(id)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_reaction(index, reaction_index, cx);
                        })),
                );
            }
            content = content.child(row);
        }

        // Bot / Webhook 消息：给三个常用表情做一键回应，免开选择器。
        if message.is_bot {
            let mut quick = h_flex()
                .gap_1()
                .mt_1()
                .items_center()
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_dim()))
                        .child(crate::i18n::t("快捷回应")),
                );
            for emoji in ["👍", "🎉", "👀"] {
                quick = quick.child(
                    div()
                        .h(px(22.))
                        .px_2()
                        .flex()
                        .items_center()
                        .rounded(px(6.))
                        .bg(rgb(palette::bg_sidebar()))
                        .border_1()
                        .border_color(rgb(palette::border_default()))
                        .text_size(px(12.))
                        .hover(|el| el.border_color(rgb(palette::accent())))
                        .child(emoji)
                        .id(format!("quick-react-{index}-{emoji}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.quick_react(index, emoji, cx);
                        })),
                );
            }
            content = content.child(quick);
        }

        let thread_count = app.thread_count(index);
        if thread_count > 0 {
            content = content.child(thread_badge(thread_count, index, cx));
        }
        if app.is_mine(index) {
            content = content.child(delivery_row(message, index, cx));
        }

        // 消息工具栏：添加表情回应、回复、话题、更多操作。
        {
            let add_emoji_id = format!("msg-add-emoji-{index}");
            let reply_id = format!("msg-reply-{index}");
            let thread_id = format!("msg-thread-{index}");
            let more_id = format!("msg-more-{index}");
            let menu_open = app.menu_message == Some(index);
            content = content.child(
                h_flex()
                    .relative()
                    .gap_1()
                    .mt_1()
                    .text_color(rgb(palette::text_dim()))
                    .child(
                        div()
                            .w(px(22.))
                            .h(px(20.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(4.))
                            .hover(|el| {
                                el.bg(rgb(palette::bg_channel_hover()))
                                    .text_color(rgb(palette::text_message()))
                            })
                            .child(ico(IconName::FaceSlightlySmiling, Size::XSmall))
                            .id(add_emoji_id)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.toggle_emoji_picker(Some(index));
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .h(px(20.))
                            .px_1()
                            .flex()
                            .items_center()
                            .gap_1()
                            .rounded(px(4.))
                            .hover(|el| {
                                el.bg(rgb(palette::bg_channel_hover()))
                                    .text_color(rgb(palette::text_message()))
                            })
                            .child(ico(IconName::Reply, Size::XSmall))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .child(crate::i18n::t("回复")),
                            )
                            .id(reply_id)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.toggle_reply_at(index, cx);
                            })),
                    )
                    .when(!app.is_group(), |el| {
                        el.child(
                            div()
                                .h(px(20.))
                                .px_1()
                                .flex()
                                .items_center()
                                .gap_1()
                                .rounded(px(4.))
                                .hover(|el| {
                                    el.bg(rgb(palette::bg_channel_hover()))
                                        .text_color(rgb(palette::text_message()))
                                })
                                .child(ico(IconName::MessageSquare, Size::XSmall))
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .child(if thread_count > 0 { "话题" } else { "开话题" }),
                                )
                                .id(thread_id)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.toggle_thread(index, window, cx);
                                })),
                        )
                    })
                    .child(
                        div()
                            .w(px(22.))
                            .h(px(20.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(4.))
                            .hover(|el| {
                                el.bg(rgb(palette::bg_channel_hover()))
                                    .text_color(rgb(palette::text_message()))
                            })
                            .child(ico(IconName::Ellipsis, Size::XSmall))
                            .id(more_id)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.toggle_message_menu(index);
                                cx.notify();
                            })),
                    )
                    // 右键菜单走根级浮层，行内只在省略号入口时渲染。
                    .when(menu_open && app.menu_message_point.is_none(), |el| {
                        el.child(message_menu::render(index, app, cx))
                    }),
            );

        }

        let row =             h_flex()
                .w_full()
                .px_4()
                .gap_3()
                .items_start()
                .hover(|el| el.bg(rgb(palette::bg_message_hover())))
                .when(app.reply_highlight == Some(index), |el| {
                    el.bg(rgb(palette::bg_reaction_mine()))
                })
                .child(avatar_view)
                .child(content)
                // 右键整行：在该行任意位置唤起操作菜单，跟随光标展开。
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        let x: f32 = event.position.x.into();
                        let y: f32 = event.position.y.into();
                        this.open_message_menu_at(index, x, y, cx);
                    }),
                );
    wrap.child(row).into_any_element()
}

fn voice_manager_panel(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> Div {
    let voices: Vec<(String, String, u32, bool, Vec<String>)> = app
        .current_messages()
        .iter()
        .filter_map(|message| {
            message.voice.as_ref().map(|voice| {
                (
                    message.id.clone(),
                    message.author.to_string(),
                    voice.duration_ms,
                    voice.transcript.is_empty(),
                    voice.tags.clone(),
                )
            })
        })
        .collect();
    let selected = app.voice_manager_selected.len();
    let voice_query = app
        .voice_manager_search
        .read(cx)
        .value()
        .trim()
        .to_lowercase();
    let voice_count = voices.len();
    let visible_voices: Vec<(String, String, u32, bool, Vec<String>)> = voices
        .into_iter()
        .filter(|(_, author, _, _, tags)| {
            crate::app::voice_manager_matches(author, tags, &voice_query)
        })
        .collect();
    let no_voice_match = voice_count > 0 && visible_voices.is_empty();
    let mut rows = v_flex().gap_1();
    if no_voice_match {
        rows = rows.child(
            div()
                .px_2()
                .py_2()
                .text_size(px(11.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("没有匹配的语音消息。")),
        );
    }
    for (id, author, duration_ms, no_transcript, tags) in visible_voices {
        let checked = app.voice_manager_selected.contains(&id);
        let toggle_id = id.clone();
        let seconds = duration_ms / 1000;
        rows = rows.child(
            h_flex()
                .gap_2()
                .items_center()
                .px_2()
                .py_1()
                .rounded(px(4.))
                .bg(rgb(palette::bg_rail()))
                .child(
                    div()
                        .w(px(20.))
                        .h(px(20.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(3.))
                        .bg(rgb(if checked {
                            palette::accent()
                        } else {
                            palette::bg_sidebar()
                        }))
                        .text_size(px(10.))
                        .text_color(rgb(if checked {
                            palette::WHITE
                        } else {
                            palette::text_muted()
                        }))
                        .id(format!("voice-manager-select-{id}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_voice_manager_select(toggle_id.clone(), cx);
                        }))
                        .child(if checked { "✓" } else { "" }),
                )
                .child(
                    div()
                        .w(px(60.))
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_dim()))
                        .child(format!("{}:{:02}", seconds / 60, seconds % 60)),
                )
                .child(
                    div()
                        .w(px(80.))
                        .truncate()
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_primary()))
                        .child(author),
                )
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .text_size(px(10.))
                        .text_color(rgb(if no_transcript {
                            palette::text_dim()
                        } else {
                            palette::success()
                        }))
                        .child(if no_transcript {
                            crate::i18n::t("未转写").to_string()
                        } else {
                            crate::i18n::t("已转写").to_string()
                        }),
                )
                .when(!tags.is_empty(), |el| {
                    el.child(
                        div()
                            .text_size(px(9.))
                            .text_color(rgb(palette::text_muted()))
                            .child(
                                tags.iter()
                                    .map(|tag| format!("#{tag}"))
                                    .collect::<Vec<_>>()
                                    .join(" "),
                            ),
                    )
                }),
        );
    }
    v_flex()
        .mx_4()
        .my_1()
        .p_3()
        .gap_2()
        .rounded(px(8.))
        .bg(rgb(palette::bg_sidebar()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(if crate::i18n::is_en() {
                            format!("Voice manager · {selected} selected")
                        } else {
                            format!("语音管理 · 已选 {selected}")
                        }),
                )
                .child(
                    h_flex()
                        .gap_1()
                        .child(
                            div()
                                .px_2()
                                .h(px(22.))
                                .flex()
                                .items_center()
                                .rounded(px(4.))
                                .bg(rgb(palette::bg_rail()))
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_secondary()))
                                .id("voice-manager-all")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.voice_manager_select_all(cx);
                                }))
                                .child(crate::i18n::t("全选/清空")),
                        )
                        .child(
                            div()
                                .px_2()
                                .h(px(22.))
                                .flex()
                                .items_center()
                                .rounded(px(4.))
                                .bg(rgb(palette::accent()))
                                .text_size(px(10.))
                                .text_color(rgb(palette::WHITE))
                                .id("voice-manager-transcribe")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.voice_manager_transcribe(cx);
                                }))
                                .child(crate::i18n::t("批量转写")),
                        )
                        .child(
                            div()
                                .px_2()
                                .h(px(22.))
                                .flex()
                                .items_center()
                                .rounded(px(4.))
                                .bg(rgb(palette::bg_rail()))
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_secondary()))
                                .id("voice-manager-copy")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.voice_manager_copy(cx);
                                }))
                                .child(crate::i18n::t("复制转写")),
                        )
                        .child(
                            div()
                                .px_2()
                                .h(px(22.))
                                .flex()
                                .items_center()
                                .rounded(px(4.))
                                .bg(rgb(palette::bg_rail()))
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_secondary()))
                                .id("voice-manager-tag")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.voice_manager_tag_important(cx);
                                }))
                                .child(crate::i18n::t("标记重要")),
                        )
                        .child(
                            div()
                                .px_2()
                                .h(px(22.))
                                .flex()
                                .items_center()
                                .rounded(px(4.))
                                .bg(rgb(palette::bg_rail()))
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_secondary()))
                                .id("voice-manager-export")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.export_voice_bundle(cx);
                                }))
                                .child(crate::i18n::t("打包导出")),
                        )
                        .child(
                            div()
                                .px_2()
                                .h(px(22.))
                                .flex()
                                .items_center()
                                .rounded(px(4.))
                                .bg(rgb(palette::bg_rail()))
                                .text_size(px(10.))
                                .text_color(rgb(palette::text_dim()))
                                .id("voice-manager-close")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_voice_manager(cx);
                                }))
                                .child(crate::i18n::t("关闭")),
                        ),
                ),
        )
        .child(
            <Input as Sizable>::with_size(Input::new(&app.voice_manager_search), Size::Small)
                .w_full(),
        )
        .child(rows)
}

pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    let messages = app.current_messages_slice();
    let unread = app.current_unread_count();
    let query = app.search_query.trim().to_lowercase();
    let mut list = v_flex().flex_1().min_h_0().id("chat-message-list");

    if app.is_group() {
        list = list.child(group_announcement_banner(app, cx));
    }

    if let Some(notice) = app.forward_notice.clone() {
        list = list.child(notice_bar(notice, cx));
    }
    if let Some(notice) = app.automod_notice.clone() {
        list = list.child(automod_notice_bar(notice, cx));
    }
    if let Some(notice) = app.voice_download_notice.clone() {
        list = list.child(voice_download_notice_bar(notice, app, cx));
    }
    if let Some(notice) = app.export_notice.clone() {
        list = list.child(export_notice_bar(notice, cx));
    }
    let voice_count = messages
        .iter()
        .filter(|message| message.voice.is_some())
        .count();
    if voice_count > 0 {
        list = list.child(
            h_flex()
                .mx_4()
                .mt_1()
                .items_center()
                .child(
                    div()
                        .px_2()
                        .h(px(22.))
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(if app.voice_manager_open {
                            palette::accent()
                        } else {
                            palette::bg_rail()
                        }))
                        .text_size(px(10.))
                        .text_color(rgb(if app.voice_manager_open {
                            palette::WHITE
                        } else {
                            palette::text_secondary()
                        }))
                        .id("voice-manager-toggle")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_voice_manager(cx);
                        }))
                        .child(if crate::i18n::is_en() {
                            format!("Voice manager ({voice_count})")
                        } else {
                            format!("语音管理（{}）", voice_count)
                        }),
                ),
        );
        if app.voice_manager_open {
            list = list.child(voice_manager_panel(app, cx));
        }
    }
    if !app.voice_playlist.is_empty() {
        list = list.child(
            h_flex()
                .mx_4()
                .my_1()
                .px_3()
                .py_2()
                .gap_2()
                .items_center()
                .rounded(px(6.))
                .bg(rgb(palette::bg_sidebar()))
                .child(ico(IconName::ListMusic, Size::XSmall).text_color(rgb(palette::accent())))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(px(11.))
                        .text_color(rgb(palette::text_secondary()))
                        .child(if crate::i18n::is_en() {
                            format!(
                                "Voice playlist · {} items · {}",
                                app.voice_playlist.len(),
                                app.voice_playlist
                                    .first()
                                    .map(|item| item.label.clone())
                                    .unwrap_or_default()
                            )
                        } else {
                            format!(
                                "语音播放列表 · {} 条 · {}",
                                app.voice_playlist.len(),
                                app.voice_playlist
                                    .first()
                                    .map(|item| item.label.clone())
                                    .unwrap_or_default()
                            )
                        }),
                )
                .child(
                    div()
                        .px_2()
                        .h(px(22.))
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_rail()))
                        .text_size(px(10.))
                        .text_color(rgb(palette::text_secondary()))
                        .id("voice-playlist-next")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.advance_voice_playlist(cx);
                        }))
                        .child(crate::i18n::t("下一首")),
                )
                .child(
                    div()
                        .px_2()
                        .h(px(22.))
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_rail()))
                        .text_size(px(10.))
                        .text_color(rgb(palette::danger()))
                        .id("voice-playlist-clear")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.clear_voice_playlist(cx);
                        }))
                        .child(crate::i18n::t("清空")),
                ),
        );
    }

    if !query.is_empty() {
        let count = messages
            .iter()
            .filter(|m| m.text.to_lowercase().contains(&query))
            .count();
        list = list.child(
            h_flex()
                .px_4()
                .py_2()
                .gap_2()
                .text_size(px(12.))
                .text_color(rgb(palette::text_secondary()))
                .child(if crate::i18n::is_en() {
                    format!("Search \"{}\" — {} results", app.search_query, count)
                } else {
                    format!("搜索 “{}” — {} 条结果", app.search_query, count)
                }),
        );
    }

    let visible: Vec<usize> = if query.is_empty() {
        (0..messages.len()).collect()
    } else {
        messages
            .iter()
            .enumerate()
            .filter(|(_, message)| message.text.to_lowercase().contains(&query))
            .map(|(index, _)| index)
            .collect()
    };
    let first_id = visible
        .first()
        .and_then(|index| messages.get(*index))
        .map(|message| message.id.clone())
        .unwrap_or_default();
    let last_id = visible
        .last()
        .and_then(|index| messages.get(*index))
        .map(|message| message.id.clone())
        .unwrap_or_default();
    app.sync_chat_list(
        &format!("{}|{query}", app.session_key()),
        &first_id,
        &last_id,
        visible.len(),
    );

    if let Some(index) = app.pending_chat_reveal.borrow_mut().take() {
        app.chat_list.scroll_to_reveal_item(index);
    }

    let scroll_handle = cx.entity().downgrade();
    app.chat_list.set_scroll_handler(move |event, _window, cx| {
        let start = event.visible_range.start;
        let at_bottom = crate::app::scroll_event_at_bottom(
            event.visible_range.end,
            event.count,
            event.is_following_tail,
        );
        let _ = scroll_handle.update(cx, |app, cx| {
            app.last_chat_scroll_item = start;
            app.on_message_scroll(at_bottom, cx);
        });
    });

    if app.has_more_messages() && query.is_empty() {
        list = list.child(
            h_flex()
                .w_full()
                .justify_center()
                .py_2()
                .child(
                    div()
                        .px_3()
                        .py_1()
                        .rounded(px(4.))
                        .bg(rgb(palette::bg_channel_selected()))
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_secondary()))
                        .id("load-older-messages")
                        .on_click(cx.listener(|this, _, _, cx| this.load_older_messages(cx)))
                        .child(if app.loading_older {
                            "加载中…"
                        } else {
                            "加载更早的消息"
                        }),
                ),
        );
    }

    if visible.is_empty() {
        let icon = if app.is_dm() { IconName::AtSign } else { IconName::Hash };
        list = list.child(
            v_flex()
                .flex_1()
                .items_center()
                .justify_center()
                .gap_2()
                .child(
                    div()
                        .w(px(68.))
                        .h(px(68.))
                        .rounded_full()
                        .bg(rgb(palette::bg_welcome_icon()))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(rgb(palette::text_primary()))
                        .child(ico(icon, Size::Large)),
                )
                .child(
                    div()
                        .text_size(px(20.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(if app.is_dm() {
                            app.session_title()
                        } else {
                            if crate::i18n::is_en() {
                                format!("Welcome to #{}", app.session_title())
                            } else {
                                format!("欢迎来到 #{}", app.session_title())
                            }
                        }),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(rgb(palette::text_muted()))
                        .child(if app.is_dm() {
                            "这是你们私聊的开始。"
                        } else {
                            "这里是这个频道的开始。"
                        }),
                ),
        );
    } else {
        let handle = cx.entity().downgrade();
        let row_indices = visible;
        let body = gpui_kit::list(app.chat_list.clone(), move |item, window, cx| {
            let Some(&index) = row_indices.get(item) else {
                return div().into_any_element();
            };
            let previous = item
                .checked_sub(1)
                .and_then(|prev| row_indices.get(prev).copied());
            handle
                .update(cx, |app, cx| message_row(app, cx, window, index, previous))
                .unwrap_or_else(|_| div().into_any_element())
        });
        list = list.child(div().flex_1().min_h_0().flex().child(body.flex_1()));
    }

    list
        .when(app.typing_active(), |el| {
            el.child(
                h_flex()
                    .h(px(24.))
                    .flex_shrink_0()
                    .px_4()
                    .gap_2()
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_muted()))
                    .child(
                        div()
                            .w(px(6.))
                            .h(px(6.))
                            .rounded_full()
                            .bg(rgb(palette::success())),
                    )
                    .child(app.typing_label()),
            )
        })
        .when(unread > 0, |el| el.child(unread_pill(unread, cx)))
        .when(unread == 0 && app.has_remembered_position(), |el| {
            el.child(history_pill(cx))
        })
        .into_any_element()
}


#[cfg(test)]
mod tests {
    use super::{call_duration, url_at};

    #[test]
    fn formats_call_summary_duration() {
        assert_eq!(call_duration(4), "4 秒");
        assert_eq!(call_duration(125), "2 分 5 秒");
        assert_eq!(call_duration(3_700), "1 小时 1 分");
    }

    fn chars(text: &str) -> Vec<char> {
        text.chars().collect()
    }

    #[test]
    fn urls_stop_at_punctuation_and_whitespace() {
        let text = chars("看 https://example.com/a?b=1。然后 https://b.com/x");
        let (url, end) = url_at(&text, 2).expect("url");
        assert_eq!(url, "https://example.com/a?b=1");
        assert_eq!(end, 2 + "https://example.com/a?b=1".chars().count());
        assert!(url_at(&text, 0).is_none());
    }

    #[test]
    fn rejects_incomplete_scheme() {
        let text = chars("http:// x");
        assert!(url_at(&text, 0).is_none());
    }
}
