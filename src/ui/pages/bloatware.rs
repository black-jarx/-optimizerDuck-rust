use crate::domain::models::BloatwareClassification;
use crate::services::bloatware::{remove_package, scan_bloatware};
use crate::ui::components::{badge, card, page_header};
use crate::ui::shell::MainWindow;
use crate::ui::theme::ThemeColors;
use gpui::{div, prelude::*, px, Context, CursorStyle, FontWeight, IntoElement};

pub fn render(win: &MainWindow, c: ThemeColors, cx: &mut Context<MainWindow>) -> impl IntoElement {
    let s = &win.state;
    let selected_count = s.bloatware_items.iter().filter(|i| i.selected).count();

    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(page_header(
            s.i18n.t("Bloatware.Header.Title").to_string(),
            s.i18n.t("Bloatware.Header.Description").to_string(),
            c,
        ))
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(8.))
                .child(
                    div()
                        .id("bloat_scan")
                        .px(px(14.))
                        .py(px(8.))
                        .rounded(px(6.))
                        .bg(c.accent)
                        .text_color(c.accent_text)
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .cursor(CursorStyle::PointingHand)
                        .on_click(cx.listener(|this, _, _, cx| {
                            let items = scan_bloatware();
                            let count = items.len();
                            this.state.bloatware_items = items;
                            this.state.bloatware_scanned = true;
                            this.state.set_banner(format!("Scanned {count} removable AppX packages."), false);
                            cx.notify();
                        }))
                        .child("Scan Packages"),
                )
                .child(
                    div()
                        .id("bloat_sel_safe")
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(6.))
                        .bg(c.surface_elevated)
                        .border_1()
                        .border_color(c.border)
                        .text_sm()
                        .text_color(c.text)
                        .cursor(CursorStyle::PointingHand)
                        .on_click(cx.listener(|this, _, _, cx| {
                            for item in &mut this.state.bloatware_items {
                                if item.classification == BloatwareClassification::Safe {
                                    item.selected = true;
                                }
                            }
                            cx.notify();
                        }))
                        .child("Select All Safe"),
                )
                .child(
                    div()
                        .id("bloat_desel")
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(6.))
                        .bg(c.surface_elevated)
                        .border_1()
                        .border_color(c.border)
                        .text_sm()
                        .text_color(c.text)
                        .cursor(CursorStyle::PointingHand)
                        .on_click(cx.listener(|this, _, _, cx| {
                            for item in &mut this.state.bloatware_items {
                                item.selected = false;
                            }
                            cx.notify();
                        }))
                        .child("Clear Selection"),
                )
                .children(if selected_count > 0 {
                    vec![div()
                        .id("bloat_remove")
                        .px(px(14.))
                        .py(px(8.))
                        .rounded(px(6.))
                        .bg(c.danger_bg)
                        .text_color(c.risky)
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .cursor(CursorStyle::PointingHand)
                        .on_click(cx.listener(|this, _, _, cx| {
                            let remove_prov = this.state.settings.bloatware.remove_provisioned;
                            let selected: Vec<_> = this
                                .state
                                .bloatware_items
                                .iter()
                                .filter(|i| i.selected)
                                .cloned()
                                .collect();
                            let mut removed = 0usize;
                            let mut failed = 0usize;
                            for pkg in &selected {
                                if remove_package(pkg, remove_prov).is_ok() {
                                    removed += 1;
                                } else {
                                    failed += 1;
                                }
                            }
                            this.state.bloatware_items = scan_bloatware();
                            this.state.set_banner(
                                format!("Removed {removed} package(s), {failed} failed."),
                                failed > 0,
                            );
                            cx.notify();
                        }))
                        .child(format!("Remove Selected ({selected_count})"))]
                } else {
                    vec![]
                }),
        )
        .child(if !s.bloatware_scanned {
            card(c)
                .child(div().text_sm().text_color(c.text_muted).child("Click 'Scan Packages' to enumerate installed AppX packages."))
                .into_any_element()
        } else if s.bloatware_items.is_empty() {
            card(c)
                .child(div().text_sm().text_color(c.text_muted).child("No removable AppX packages found."))
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .children(s.bloatware_items.iter().enumerate().map(|(idx, item)| {
                    let (cls_label, cls_color) = match item.classification {
                        BloatwareClassification::Safe => ("Safe", c.safe),
                        BloatwareClassification::Caution => ("Caution", c.moderate),
                        BloatwareClassification::Unusual => ("Unusual", c.risky),
                    };
                    let selected = item.selected;
                    card(c)
                        .id(("bloat_row", idx))
                        .flex()
                        .flex_row()
                        .justify_between()
                        .items_center()
                        .cursor(CursorStyle::PointingHand)
                        .border_color(if selected { c.accent } else { c.border })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(p) = this.state.bloatware_items.get_mut(idx) {
                                p.selected = !p.selected;
                            }
                            cx.notify();
                        }))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.))
                                        .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(c.text).child(format!("{} {}", if selected { "☑" } else { "☐" }, item.name)))
                                        .child(badge(cls_label, cls_color, c.bg)),
                                )
                                .child(div().text_xs().text_color(c.text_muted).child(format!("v{} • {}", item.version, item.package_full_name))),
                        )
                }))
                .into_any_element()
        })
}
