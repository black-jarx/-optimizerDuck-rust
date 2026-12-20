use crate::app_state::Route;
use crate::common::format::format_relative_time;
use crate::domain::models::{
    OptimizationCategoryId, OptimizationPresence, OptimizationRisk,
};
use crate::domain::optimizations::bloatware_and_services::optional_feature_groups;
use crate::services::optimization_runner::apply_optimization;
use crate::services::revert_manager::execute_revert;
use crate::ui::components::{badge, card, page_header, risk_badge, state_badge};
use crate::ui::shell::MainWindow;
use crate::ui::theme::ThemeColors;
use gpui::{div, prelude::*, px, Context, CursorStyle, FontWeight, IntoElement};
use std::collections::HashMap;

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
            "Optimize Windows",
            "Choose a category to review, apply, or revert optimizations.",
            c,
        ))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .children(OptimizationCategoryId::ALL.iter().copied().map(|cat| {
                    let count = s.optimizations.iter().filter(|o| o.category == cat).count();
                    let applied = s
                        .optimizations
                        .iter()
                        .filter(|o| {
                            o.category == cat
                                && s.opt_states
                                    .get(o.key)
                                    .map(|st| matches!(st.presence, OptimizationPresence::Applied | OptimizationPresence::AlreadyOptimal))
                                    .unwrap_or(false)
                        })
                        .count();

                    card(c)
                        .id(("opt_cat", cat as usize))
                        .flex()
                        .flex_row()
                        .justify_between()
                        .items_center()
                        .cursor(CursorStyle::PointingHand)
                        .hover(|el| el.bg(c.surface_hover))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.state.route = Route::OptimizeCategory(cat);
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
                                .child(badge(format!("{applied}/{count} active"), c.accent, c.surface_elevated))
                                .child(div().text_color(c.text_muted).child("→")),
                        )
                })),
        )
}

pub fn render_category(
    win: &MainWindow,
    cat: OptimizationCategoryId,
    c: ThemeColors,
    cx: &mut Context<MainWindow>,
) -> impl IntoElement {
    let s = &win.state;
    let risk_filter = s.opt_risk_filter;
    let items: Vec<_> = s
        .optimizations
        .iter()
        .filter(|o| o.category == cat)
        .filter(|o| risk_filter.map(|rf| o.risk == rf).unwrap_or(true))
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
                        .id("opt_back")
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
                            this.state.route = Route::Optimize;
                            cx.notify();
                        }))
                        .child("← All Categories"),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(8.))
                .child(filter_chip("All Risks", risk_filter.is_none(), None, c, cx))
                .child(filter_chip("Safe", risk_filter == Some(OptimizationRisk::Safe), Some(OptimizationRisk::Safe), c, cx))
                .child(filter_chip("Moderate", risk_filter == Some(OptimizationRisk::Moderate), Some(OptimizationRisk::Moderate), c, cx))
                .child(filter_chip("Risky", risk_filter == Some(OptimizationRisk::Risky), Some(OptimizationRisk::Risky), c, cx)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .children(items.into_iter().enumerate().map(|(idx, opt)| {
                    let st = s.opt_states.get(opt.key).cloned().unwrap_or_default();
                    let opt_key = opt.key;
                    let can_revert = st.has_revert_data;
                    let is_applied = matches!(
                        st.presence,
                        OptimizationPresence::Applied | OptimizationPresence::Unverified
                    );
                    let show_optional = opt_key == "BloatwareAndServices.DisableOptionalFeatureServices";
                    let show_hiber = opt_key == "PowerManagement.DisableHibernateAndFastStartup";

                    let mut node = card(c).flex().flex_col().gap(px(10.)).child(
                        div()
                            .flex()
                            .flex_row()
                            .justify_between()
                            .items_start()
                            .gap(px(12.))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.))
                                    .flex_1()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .flex_wrap()
                                            .items_center()
                                            .gap(px(8.))
                                            .child(
                                                div()
                                                    .text_base()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(c.text)
                                                    .child(opt.name),
                                            )
                                            .child(risk_badge(opt.risk, c))
                                            .child(state_badge(st.presence, c)),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(c.text_muted)
                                            .child(opt.description),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .flex_wrap()
                                            .gap(px(6.))
                                            .children(opt.tags.iter().map(|t| {
                                                badge(t.label(), c.text_muted, c.bg)
                                            }))
                                            .children(if !opt.restart.label().is_empty() {
                                                vec![badge(opt.restart.label(), c.info, c.bg)]
                                            } else {
                                                vec![]
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .items_end()
                                    .gap(px(6.))
                                    .child(if can_revert || is_applied {
                                        div()
                                            .id(("revert_opt", idx))
                                            .px(px(14.))
                                            .py(px(6.))
                                            .rounded(px(6.))
                                            .bg(c.danger_bg)
                                            .text_color(c.risky)
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .cursor(CursorStyle::PointingHand)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                let res = execute_revert(opt_key);
                                                this.state.refresh_optimization_states();
                                                this.state.set_banner(res.message, !res.succeeded);
                                                cx.notify();
                                            }))
                                            .child("Revert")
                                    } else {
                                        let opt_clone = opt.clone();
                                        div()
                                            .id(("apply_opt", idx))
                                            .px(px(14.))
                                            .py(px(6.))
                                            .rounded(px(6.))
                                            .bg(if st.condition_met { c.accent } else { c.surface_elevated })
                                            .text_color(if st.condition_met { c.accent_text } else { c.text_muted })
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .cursor(CursorStyle::PointingHand)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                let mut opts: HashMap<String, String> = HashMap::new();
                                                if opt_clone.key == "BloatwareAndServices.DisableOptionalFeatureServices" {
                                                    for (k, v) in &this.state.opt_optional_features {
                                                        if *v {
                                                            opts.insert(k.clone(), "true".into());
                                                        }
                                                    }
                                                } else if opt_clone.key == "PowerManagement.DisableHibernateAndFastStartup" {
                                                    opts.insert("Mode".into(), this.state.hibernate_mode.clone());
                                                }
                                                let res = apply_optimization(&opt_clone, &this.state.sysinfo, &opts);
                                                this.state.refresh_optimization_states();
                                                this.state.set_banner(res.message, !res.succeeded);
                                                cx.notify();
                                            }))
                                            .child("Apply")
                                    })
                                    .children(st.applied_at.map(|at| {
                                        div()
                                            .text_xs()
                                            .text_color(c.text_muted)
                                            .child(format_relative_time(at))
                                    })),
                            ),
                    );

                    if !st.condition_met && !st.condition_reason.is_empty() {
                        node = node.child(
                            div()
                                .text_xs()
                                .text_color(c.moderate)
                                .child(format!("Note: {}", st.condition_reason)),
                        );
                    }

                    if show_optional {
                        node = node.child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .gap(px(8.))
                                .pt(px(4.))
                                .children(optional_feature_groups().into_iter().enumerate().map(|(gi, (gkey, label, _))| {
                                    let checked = s.opt_optional_features.get(gkey).copied().unwrap_or(false);
                                    div()
                                        .id(("opt_grp", gi))
                                        .px(px(10.))
                                        .py(px(4.))
                                        .rounded(px(6.))
                                        .border_1()
                                        .border_color(if checked { c.accent } else { c.border })
                                        .bg(if checked { c.surface_elevated } else { c.bg })
                                        .text_xs()
                                        .text_color(if checked { c.accent } else { c.text_muted })
                                        .cursor(CursorStyle::PointingHand)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            let cur = this.state.opt_optional_features.get(gkey).copied().unwrap_or(false);
                                            this.state.opt_optional_features.insert(gkey.to_string(), !cur);
                                            cx.notify();
                                        }))
                                        .child(format!("{} {}", if checked { "☑" } else { "☐" }, label))
                                })),
                        );
                    }

                    if show_hiber {
                        let cur_mode = s.hibernate_mode.clone();
                        node = node.child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(px(8.))
                                .pt(px(4.))
                                .child(hiber_mode_btn("FastStartupOnly", "Fast Startup Only", cur_mode == "FastStartupOnly", c, cx))
                                .child(hiber_mode_btn("DisableAll", "Disable Hibernation Completely", cur_mode == "DisableAll", c, cx)),
                        );
                    }

                    node
                })),
        )
}

fn filter_chip(
    label: &'static str,
    active: bool,
    risk: Option<OptimizationRisk>,
    c: ThemeColors,
    cx: &mut Context<MainWindow>,
) -> impl IntoElement {
    div()
        .id(gpui::SharedString::from(format!("risk_filter_{label}")))
        .px(px(12.))
        .py(px(4.))
        .rounded(px(6.))
        .bg(if active { c.accent } else { c.surface })
        .border_1()
        .border_color(if active { c.accent } else { c.border })
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(if active { c.accent_text } else { c.text })
        .cursor(CursorStyle::PointingHand)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.state.opt_risk_filter = risk;
            cx.notify();
        }))
        .child(label)
}

fn hiber_mode_btn(
    mode: &'static str,
    label: &'static str,
    active: bool,
    c: ThemeColors,
    cx: &mut Context<MainWindow>,
) -> impl IntoElement {
    div()
        .id(gpui::SharedString::from(format!("hiber_mode_{mode}")))
        .px(px(10.))
        .py(px(4.))
        .rounded(px(6.))
        .border_1()
        .border_color(if active { c.accent } else { c.border })
        .bg(if active { c.surface_elevated } else { c.bg })
        .text_xs()
        .text_color(if active { c.accent } else { c.text_muted })
        .cursor(CursorStyle::PointingHand)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.state.hibernate_mode = mode.to_string();
            cx.notify();
        }))
        .child(label)
}
