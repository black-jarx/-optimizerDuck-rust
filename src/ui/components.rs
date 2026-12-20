use crate::domain::models::{OptimizationPresence, OptimizationRisk};
use crate::ui::theme::ThemeColors;
use gpui::{div, prelude::*, px, Div, FontWeight, SharedString};

pub fn badge(label: impl Into<SharedString>, fg: gpui::Hsla, bg: gpui::Hsla) -> Div {
    div()
        .px(px(8.))
        .py(px(2.))
        .rounded(px(6.))
        .bg(bg)
        .text_color(fg)
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .child(label.into())
}

pub fn risk_badge(risk: OptimizationRisk, c: ThemeColors) -> Div {
    let fg = match risk {
        OptimizationRisk::Safe => c.safe,
        OptimizationRisk::Moderate => c.moderate,
        OptimizationRisk::Risky => c.risky,
    };
    badge(risk.label(), fg, c.surface_elevated)
}

pub fn state_badge(presence: OptimizationPresence, c: ThemeColors) -> Div {
    let (fg, bg) = match presence {
        OptimizationPresence::Applied => (c.safe, c.success_bg),
        OptimizationPresence::AlreadyOptimal => (c.info, c.surface_elevated),
        OptimizationPresence::Drifted => (c.moderate, c.surface_elevated),
        OptimizationPresence::Unverified => (c.moderate, c.surface_elevated),
        OptimizationPresence::NotApplied => (c.text_muted, c.surface_elevated),
    };
    badge(presence.label(), fg, bg)
}

pub fn card(c: ThemeColors) -> Div {
    div()
        .bg(c.surface)
        .border_1()
        .border_color(c.border)
        .rounded(px(10.))
        .p(px(16.))
}

pub fn page_header(title: impl Into<SharedString>, subtitle: impl Into<SharedString>, c: ThemeColors) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .mb(px(16.))
        .child(
            div()
                .text_2xl()
                .font_weight(FontWeight::BOLD)
                .text_color(c.text)
                .child(title.into()),
        )
        .child(
            div()
                .text_sm()
                .text_color(c.text_muted)
                .child(subtitle.into()),
        )
}

pub fn stat_card(
    label: impl Into<SharedString>,
    value: impl Into<SharedString>,
    accent: gpui::Hsla,
    c: ThemeColors,
) -> Div {
    card(c)
        .flex()
        .flex_col()
        .gap(px(6.))
        .flex_1()
        .child(div().text_xs().text_color(c.text_muted).child(label.into()))
        .child(
            div()
                .text_lg()
                .font_weight(FontWeight::BOLD)
                .text_color(accent)
                .child(value.into()),
        )
}
