use crate::common::format::format_bytes;
use crate::services::disk_cleanup::{clean_selected_items, scan_cleanup_items};
use crate::ui::components::{badge, card, page_header};
use crate::ui::shell::MainWindow;
use crate::ui::theme::ThemeColors;
use gpui::{div, prelude::*, px, Context, CursorStyle, FontWeight, IntoElement};

pub fn render(win: &MainWindow, c: ThemeColors, cx: &mut Context<MainWindow>) -> impl IntoElement {
    let s = &win.state;
    let total_selected: u64 = s
        .cleanup_items
        .iter()
        .filter(|i| i.selected)
        .map(|i| i.size_bytes)
        .sum();

    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(page_header(
            "Disk Cleanup",
            "Reclaim disk space by removing temp files, shader caches, update downloads, and Recycle Bin items.",
            c,
        ))
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(8.))
                .child(
                    div()
                        .id("cleanup_scan")
                        .px(px(14.))
                        .py(px(8.))
                        .rounded(px(6.))
                        .bg(c.accent)
                        .text_color(c.accent_text)
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .cursor(CursorStyle::PointingHand)
                        .on_click(cx.listener(|this, _, _, cx| {
                            let items = scan_cleanup_items();
                            let total: u64 = items.iter().map(|i| i.size_bytes).sum();
                            this.state.cleanup_items = items;
                            this.state.cleanup_scanned = true;
                            this.state.set_banner(format!("Scanned {} of reclaimable space.", format_bytes(total)), false);
                            cx.notify();
                        }))
                        .child("Scan Disk"),
                )
                .children(if s.cleanup_scanned && s.cleanup_items.iter().any(|i| i.selected) {
                    vec![div()
                        .id("cleanup_run")
                        .px(px(14.))
                        .py(px(8.))
                        .rounded(px(6.))
                        .bg(c.danger_bg)
                        .text_color(c.risky)
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .cursor(CursorStyle::PointingHand)
                        .on_click(cx.listener(|this, _, _, cx| {
                            let (freed, errors) = clean_selected_items(&this.state.cleanup_items);
                            this.state.cleanup_items = scan_cleanup_items();
                            if errors.is_empty() {
                                this.state.set_banner(format!("Cleaned {} of files.", format_bytes(freed)), false);
                            } else {
                                this.state.set_banner(format!("Cleaned {} ({} warnings).", format_bytes(freed), errors.len()), true);
                            }
                            cx.notify();
                        }))
                        .child(format!("Clean Selected ({})", format_bytes(total_selected)))]
                } else {
                    vec![]
                }),
        )
        .child(if !s.cleanup_scanned {
            card(c)
                .child(div().text_sm().text_color(c.text_muted).child("Click 'Scan Disk' to calculate safe-to-clean storage sizes."))
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .children(s.cleanup_items.iter().enumerate().map(|(idx, item)| {
                    let selected = item.selected;
                    card(c)
                        .id(("clean_row", idx))
                        .flex()
                        .flex_row()
                        .justify_between()
                        .items_center()
                        .cursor(CursorStyle::PointingHand)
                        .border_color(if selected { c.accent } else { c.border })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(it) = this.state.cleanup_items.get_mut(idx) {
                                it.selected = !it.selected;
                            }
                            cx.notify();
                        }))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(c.text).child(format!("{} {}", if selected { "☑" } else { "☐" }, item.name)))
                                .child(div().text_xs().text_color(c.text_muted).child(item.description.clone())),
                        )
                        .child(badge(format_bytes(item.size_bytes), c.accent, c.bg))
                }))
                .into_any_element()
        })
}
