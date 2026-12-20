use crate::services::startup_manager::{delete_startup_entry, list_startup_entries};
use crate::ui::components::{badge, card, page_header};
use crate::ui::shell::MainWindow;
use crate::ui::theme::ThemeColors;
use gpui::{div, prelude::*, px, Context, CursorStyle, FontWeight, IntoElement};

pub fn render(win: &MainWindow, c: ThemeColors, cx: &mut Context<MainWindow>) -> impl IntoElement {
    let s = &win.state;

    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(page_header(
            "Startup Manager",
            "Inspect and remove registry Run and RunOnce startup entries.",
            c,
        ))
        .child(
            div()
                .flex()
                .flex_row()
                .child(
                    div()
                        .id("startup_scan")
                        .px(px(14.))
                        .py(px(8.))
                        .rounded(px(6.))
                        .bg(c.accent)
                        .text_color(c.accent_text)
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .cursor(CursorStyle::PointingHand)
                        .on_click(cx.listener(|this, _, _, cx| {
                            let items = list_startup_entries();
                            let count = items.len();
                            this.state.startup_items = items;
                            this.state.startup_scanned = true;
                            this.state.set_banner(format!("Found {count} startup entries."), false);
                            cx.notify();
                        }))
                        .child("Refresh Startup Items"),
                ),
        )
        .child(if !s.startup_scanned {
            card(c)
                .child(div().text_sm().text_color(c.text_muted).child("Click 'Refresh Startup Items' to load Run/RunOnce entries."))
                .into_any_element()
        } else if s.startup_items.is_empty() {
            card(c)
                .child(div().text_sm().text_color(c.text_muted).child("No startup entries found."))
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .children(s.startup_items.iter().enumerate().map(|(idx, entry)| {
                    let entry_clone = entry.clone();
                    card(c)
                        .flex()
                        .flex_row()
                        .justify_between()
                        .items_center()
                        .gap(px(12.))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .flex_1()
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.))
                                        .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(c.text).child(entry.name.clone()))
                                        .child(badge(entry.location.clone(), c.info, c.bg)),
                                )
                                .child(div().text_xs().text_color(c.text_muted).child(entry.command.clone())),
                        )
                        .child(
                            div()
                                .id(("startup_del", idx))
                                .px(px(12.))
                                .py(px(6.))
                                .rounded(px(6.))
                                .bg(c.danger_bg)
                                .text_color(c.risky)
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .cursor(CursorStyle::PointingHand)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    match delete_startup_entry(&entry_clone) {
                                        Ok(()) => {
                                            this.state.startup_items = list_startup_entries();
                                            this.state.set_banner(format!("Removed startup entry: {}", entry_clone.name), false);
                                        }
                                        Err(e) => this.state.set_banner(e, true),
                                    }
                                    cx.notify();
                                }))
                                .child("Remove"),
                        )
                }))
                .into_any_element()
        })
}
