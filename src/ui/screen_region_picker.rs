//! 屏幕共享区域选择：在实时预览上拖拽矩形，应用后重启采集并裁剪。
//!
//! 仅在本端正在共享屏幕时打开；预览使用本端屏幕帧，因此选区与最终画面一致。

use std::sync::{Arc, Mutex};

use gpui_kit::*;

use crate::app::DiscordApp;
use crate::ui::theme::palette;

use gpui_kit::component::{h_flex, v_flex};

struct RegionDrag;
struct RegionGhost;

impl Render for RegionGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(1.)).h(px(1.))
    }
}

/// 渲染区域选择器；未打开时返回空元素。
pub fn render(app: &DiscordApp, cx: &mut Context<DiscordApp>) -> AnyElement {
    if !app.screen_region_picker_open {
        return div().into_any_element();
    }

    let (target_w, target_h) = app
        .screen_target_last
        .as_ref()
        .map(|target| (target.width.max(1), target.height.max(1)))
        .unwrap_or((16, 9));
    let preview_w: f32 = 720.0;
    let preview_h = (preview_w * target_h as f32 / target_w as f32).clamp(240.0, 520.0);
    let frame = app
        .video_frames
        .get(&("你".to_string(), "screen".to_string()))
        .map(|(frame, _)| frame.clone());
    let draft = app.screen_region_draft;
    let hint = if crate::i18n::is_en() {
        match draft {
            Some(region) => format!(
                "Selected {:.0}% of screen ({:.0}% × {:.0}%)",
                region.fraction() * 100.0,
                region.width * 100.0,
                region.height * 100.0
            ),
            None => "Drag on the preview to select a region; leave empty to keep the full screen".to_string(),
        }
    } else {
        match draft {
            Some(region) => format!(
                "已选 {:.0}% 画面（{:.0}% × {:.0}%）",
                region.fraction() * 100.0,
                region.width * 100.0,
                region.height * 100.0
            ),
            None => "在预览上按住拖动选择区域；不选择则保持整屏".to_string(),
        }
    };

    let drag_start: Arc<Mutex<Option<(f32, f32)>>> = Arc::new(Mutex::new(None));
    let drag_start_for_drag = drag_start.clone();
    let drag_start_for_move = drag_start.clone();

    let mut canvas = div()
        .relative()
        .w(px(preview_w))
        .h(px(preview_h))
        .rounded(px(6.))
        .overflow_hidden()
        .bg(rgb(palette::bg_rail()))
        .id("screen-region-canvas")
        .on_drag(RegionDrag, move |_drag, offset, _window, cx| {
            let x: f32 = offset.x.into();
            let y: f32 = offset.y.into();
            if let Ok(mut guard) = drag_start_for_drag.lock() {
                *guard = Some((x, y));
            }
            cx.new(|_| RegionGhost)
        })
        .on_drag_move::<RegionDrag>(cx.listener(
            move |this, event: &DragMoveEvent<RegionDrag>, _window, cx| {
                let width: f32 = event.bounds.size.width.into();
                let height: f32 = event.bounds.size.height.into();
                if width <= 0.0 || height <= 0.0 {
                    return;
                }
                let relative_x: f32 =
                    (event.event.position.x - event.bounds.origin.x).into();
                let relative_y: f32 =
                    (event.event.position.y - event.bounds.origin.y).into();
                let end_x = (relative_x / width).clamp(0.0, 1.0);
                let end_y = (relative_y / height).clamp(0.0, 1.0);
                let start = drag_start_for_move
                    .lock()
                    .ok()
                    .and_then(|guard| *guard)
                    .map(|(x, y)| {
                        (
                            (x / width).clamp(0.0, 1.0),
                            (y / height).clamp(0.0, 1.0),
                        )
                    })
                    .unwrap_or((end_x, end_y));
                let x = start.0.min(end_x);
                let y = start.1.min(end_y);
                let region_w = (end_x - x).max(crate::voice::ScreenRegion::MIN_SIZE);
                let region_h = (end_y - y).max(crate::voice::ScreenRegion::MIN_SIZE);
                this.set_screen_region_draft(x, y, region_w, region_h, cx);
            },
        ));

    if let Some(frame) = frame {
        canvas = canvas.child(
            img(ImageSource::Render(frame))
                .w_full()
                .h_full()
                .object_fit(ObjectFit::Cover),
        );
    } else {
        canvas = canvas.child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.))
                .text_color(rgb(palette::text_dim()))
                .child(crate::i18n::t("等待共享画面…")),
        );
    }
    if let Some(region) = draft {
        canvas = canvas.child(
            div()
                .absolute()
                .left(relative(region.x))
                .top(relative(region.y))
                .w(relative(region.width))
                .h(relative(region.height))
                .border_2()
                .border_color(rgb(palette::accent()))
                .bg(rgba(0x5865f222)),
        );
    }

    let mut card = v_flex()
        .w(px(760.))
        .gap_3()
        .p_4()
        .rounded(px(10.))
        .bg(rgb(palette::bg_chat()))
        .border_1()
        .border_color(rgb(palette::border_default()))
        .shadow_lg()
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::text_primary()))
                        .child(crate::i18n::t("选择共享区域")),
                )
                .child(
                    div()
                        .id("screen-region-close")
                        .px_2()
                        .py_1()
                        .rounded(px(4.))
                        .text_size(px(12.))
                        .text_color(rgb(palette::text_secondary()))
                        .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                        .child(crate::i18n::t("取消"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.cancel_screen_region_picker(cx)
                        })),
                ),
        )
        .child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::text_dim()))
                .child(hint),
        )
        .child(canvas);

    if let Some(note) = &app.screen_region_note {
        card = card.child(
            div()
                .text_size(px(12.))
                .text_color(rgb(palette::danger()))
                .child(note.clone()),
        );
    }

    card = card.child(
        h_flex()
            .justify_end()
            .gap_2()
            .child(
                div()
                    .id("screen-region-reset")
                    .px_3()
                    .py_1()
                    .rounded(px(4.))
                    .bg(rgb(palette::bg_sidebar()))
                    .text_size(px(12.))
                    .text_color(rgb(palette::text_secondary()))
                    .hover(|el| el.bg(rgb(palette::bg_toolbar_hover())))
                    .child(crate::i18n::t("恢复整屏"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.apply_screen_region(false, cx)
                    })),
            )
            .child(
                div()
                    .id("screen-region-apply")
                    .px_3()
                    .py_1()
                    .rounded(px(4.))
                    .bg(rgb(palette::accent()))
                    .text_size(px(12.))
                    .text_color(rgb(palette::WHITE))
                    .hover(|el| el.bg(rgb(palette::accent_hover())))
                    .child(crate::i18n::t("应用选区"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.apply_screen_region(true, cx)
                    })),
            ),
    );

    v_flex()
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
                .id("screen-region-backdrop")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.cancel_screen_region_picker(cx)
                })),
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
                .child(card),
        )
        .into_any_element()
}
