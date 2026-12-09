use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::theme::palette;

use gpui_kit::component::{h_flex, v_flex};

/// 常用表情列表。点击后插入输入框草稿或作为消息回应。
const EMOJIS: &[&str] = &[
    "😀", "😂", "🥹", "😍", "🤔", "😎", "🥳", "😭", "👍", "👎", "👏", "🙌", "🤝", "💪", "🙏",
    "❤️", "🔥", "✨", "🎉", "💡", "🚀", "👀", "✅", "🎨", "😅", "🤣", "😊", "😉", "🥺", "😴",
];

/// 表情选择器弹层：绝对定位在输入框上方，点击表情触发 app.pick_emoji。
pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> impl IntoElement {
    let mut grid = v_flex().gap_1();

    let customs = app.active_server_emojis();
    if !customs.is_empty() && app.emoji_target.is_none() {
        grid = grid.child(
            div()
                .px_1()
                .text_size(px(10.5))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("服务器表情")),
        );
        for row in customs.chunks(8) {
            let mut line = h_flex().gap_1();
            for emoji in row {
                let name = emoji.name.clone();
                let cell: AnyElement = if let Some(render) = app.emoji_images.get(&emoji.url) {
                    img(ImageSource::Render(render.clone()))
                        .w(px(26.))
                        .h(px(26.))
                        .object_fit(ObjectFit::Contain)
                        .into_any_element()
                } else {
                    div()
                        .text_size(px(9.))
                        .text_color(rgb(palette::text_dim()))
                        .child(format!(":{}:", emoji.name))
                        .into_any_element()
                };
                line = line.child(
                    div()
                        .w(px(34.))
                        .h(px(34.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(6.))
                        .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                        .id(format!("custom-emoji-{}", emoji.id))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.insert_custom_emoji(name.clone(), window, cx);
                        }))
                        .child(cell),
                );
            }
            grid = grid.child(line);
        }
    }

    for row in EMOJIS.chunks(8) {
        let mut line = h_flex().gap_1();
        for &emoji in row {
            let picked = emoji;
            line = line.child(
                div()
                    .w(px(34.))
                    .h(px(34.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.))
                    .text_size(px(20.))
                    .hover(|el| el.bg(rgb(palette::bg_channel_hover())))
                    .id(format!("emoji-{picked}"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.pick_emoji(picked, window, cx);
                    })),
            );
        }
        grid = grid.child(line);
    }

    div()
        .absolute()
        .bottom(px(52.))
        .right(px(16.))
        .w(px(320.))
        .p_2()
        .rounded(px(10.))
        .bg(rgb(palette::bg_sidebar()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .shadow_lg()
        .child(grid)
}
