use crate::app_state::Route;
use crate::domain::models::{CustomizeBehavior, CustomizeCategoryId, RecommendationState};
use crate::services::customize_runner::{apply_dropdown, apply_toggle};
use crate::ui::components::{badge, card, page_header};
use crate::ui::shell::MainWindow;
use crate::ui::theme::ThemeColors;
use gpui::{div, prelude::*, px, Context, CursorStyle, FontWeight, IntoElement};

pub fn render_overview(
    win: &MainWindow,
    c: ThemeColors,
    cx: &mut Context<MainWindow>,
) -> impl IntoElement {
    let s = &win.state;
    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(page_header(
            "Customize Windows",
            "Personalize taskbar, desktop icons, File Explorer, gaming, and system features.",
            c,
        ))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .children(CustomizeCategoryId::ALL.iter().copied().map(|cat| {
                    let count = s.customize_settings.iter().filter(|d| d.category == cat).count();
                    card(c)
                        .id(("cust_cat", cat as usize))
                        .flex()
                        .flex_row()
                        .justify_between()
                        .items_center()
                        .cursor(CursorStyle::PointingHand)
                        .hover(|el| el.bg(c.surface_hover))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.state.route = Route::CustomizeCategory(cat);
                            cx.notify();
                        }))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .child(
                                    div()
                                        .text_base()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(c.text)
                                        .child(cat.title()),
                                )
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(c.text_muted)
                                        .child(cat.description()),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(10.))
                                .child(badge(format!("{count} settings"), c.accent, c.surface_elevated))
                                .child(div().text_color(c.text_muted).child("→")),
                        )
                })),
        )
}

pub fn render_category(
    win: &MainWindow,
    cat: CustomizeCategoryId,
    c: ThemeColors,
    cx: &mut Context<MainWindow>,
) -> impl IntoElement {
    let s = &win.state;
    let settings: Vec<_> = s
        .customize_settings
        .iter()
        .filter(|d| d.category == cat)
        .cloned()
        .collect();

    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .items_center()
                .child(page_header(cat.title(), cat.description(), c))
                .child(
                    div()
                        .id("cust_back")
                        .px(px(12.))
                        .py(px(6.))
                        .rounded(px(6.))
                        .bg(c.surface_elevated)
                        .border_1()
                        .border_color(c.border)
                        .text_sm()
                        .text_color(c.text)
                        .cursor(CursorStyle::PointingHand)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.route = Route::Customize;
                            cx.notify();
                        }))
                        .child("← All Categories"),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .children(settings.into_iter().enumerate().map(|(idx, def)| {
                    let rec_badge = match def.recommendation {
                        RecommendationState::On => Some(badge("Recommended: ON", c.safe, c.bg)),
                        RecommendationState::Off => Some(badge("Recommended: OFF", c.moderate, c.bg)),
                        RecommendationState::Depends => Some(badge("Preference", c.info, c.bg)),
                        RecommendationState::None => None,
                    };

                    let control = match &def.behavior {
                        CustomizeBehavior::Dropdown(options) => {
                            let cur = s.customize_dropdowns.get(def.key).cloned().unwrap_or_default();
                            let opts_clone = options.clone();
                            let def_clone = def.clone();
                            div()
                                .flex()
                                .flex_row()
                                .gap(px(6.))
                                .children(opts_clone.into_iter().enumerate().map(|(oi, opt)| {
                                    let active = cur == opt.key;
                                    let def_c = def_clone.clone();
                                    let okey = opt.key.clone();
                                    div()
                                        .id(("cust_dd", idx * 16 + oi))
                                        .px(px(10.))
                                        .py(px(5.))
                                        .rounded(px(6.))
                                        .bg(if active { c.accent } else { c.surface_elevated })
                                        .text_color(if active { c.accent_text } else { c.text })
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .cursor(CursorStyle::PointingHand)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            match apply_dropdown(&def_c, &okey) {
                                                Ok(()) => {
                                                    this.state.customize_dropdowns.insert(def_c.key.to_string(), okey.clone());
                                                    this.state.set_banner(format!("Updated {} → {}", def_c.name, okey), false);
                                                }
                                                Err(e) => this.state.set_banner(e, true),
                                            }
                                            cx.notify();
                                        }))
                                        .child(opt.label)
                                }))
                                .into_any_element()
                        }
                        _ => {
                            let is_on = s.customize_toggles.get(def.key).copied().unwrap_or(false);
                            let def_c = def.clone();
                            div()
                                .id(("cust_tog", idx))
                                .px(px(14.))
                                .py(px(6.))
                                .rounded(px(999.))
                                .bg(if is_on { c.accent } else { c.surface_elevated })
                                .text_color(if is_on { c.accent_text } else { c.text_muted })
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .cursor(CursorStyle::PointingHand)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let next = !is_on;
                                    match apply_toggle(&def_c, next) {
                                        Ok(()) => {
                                            this.state.customize_toggles.insert(def_c.key.to_string(), next);
                                            this.state.set_banner(format!("{} turned {}", def_c.name, if next { "ON" } else { "OFF" }), false);
                                        }
                                        Err(e) => this.state.set_banner(e, true),
                                    }
                                    cx.notify();
                                }))
                                .child(if is_on { "ON" } else { "OFF" })
                                .into_any_element()
                        }
                    };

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
                                .gap(px(3.))
                                .flex_1()
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.))
                                        .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(c.text).child(def.name))
                                        .child(badge(def.section, c.text_muted, c.bg))
                                        .children(rec_badge),
                                )
                                .child(div().text_xs().text_color(c.text_muted).child(def.description)),
                        )
                        .child(control)
                })),
        )
}
