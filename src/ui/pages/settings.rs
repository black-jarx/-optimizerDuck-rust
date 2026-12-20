use crate::common::constants::{
    APP_NAME, APP_VERSION, DISCORD_INVITE_URL, GITHUB_REPO_URL, SUPPORTED_LANGUAGES, WEBSITE_URL,
};
use crate::domain::config::AppTheme;
use crate::services::restore_point::create_restore_point;
use crate::services::shell::{open_url, restart_explorer};
use crate::ui::components::{card, page_header};
use crate::ui::shell::MainWindow;
use crate::ui::theme::ThemeColors;
use gpui::{div, prelude::*, px, Context, CursorStyle, FontWeight, IntoElement};

pub fn render(win: &MainWindow, c: ThemeColors, cx: &mut Context<MainWindow>) -> impl IntoElement {
    let s = &win.state;
    let cur_lang = s.settings.app.language.clone();
    let cur_theme = s.settings.app.theme;
    let remove_prov = s.settings.bloatware.remove_provisioned;
    let show_notif = s.settings.optimize.show_completion_notification;

    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(page_header(
            s.i18n.t("Settings.Header.Title").to_string(),
            "Configure theme, language, optimization behavior, and system utilities.",
            c,
        ))
        .child(
            card(c)
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(div().text_base().font_weight(FontWeight::SEMIBOLD).text_color(c.text).child("Appearance"))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(8.))
                        .child(theme_btn("Dark Theme", AppTheme::Dark, cur_theme == AppTheme::Dark, c, cx))
                        .child(theme_btn("Light Theme", AppTheme::Light, cur_theme == AppTheme::Light, c, cx)),
                ),
        )
        .child(
            card(c)
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(div().text_base().font_weight(FontWeight::SEMIBOLD).text_color(c.text).child("Language (20 Embedded Packs)"))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(6.))
                        .children(SUPPORTED_LANGUAGES.iter().enumerate().map(|(idx, lang)| {
                            let active = cur_lang == lang.code;
                            let code = lang.code;
                            div()
                                .id(("lang_btn", idx))
                                .px(px(10.))
                                .py(px(5.))
                                .rounded(px(6.))
                                .bg(if active { c.accent } else { c.surface_elevated })
                                .text_color(if active { c.accent_text } else { c.text })
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .cursor(CursorStyle::PointingHand)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.state.settings.app.language = code.to_string();
                                    this.state.i18n.set_language(code);
                                    this.state.persist_settings();
                                    this.state.set_banner(format!("Language switched to {code}."), false);
                                    cx.notify();
                                }))
                                .child(lang.display_name)
                        })),
                ),
        )
        .child(
            card(c)
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(div().text_base().font_weight(FontWeight::SEMIBOLD).text_color(c.text).child("Preferences"))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .justify_between()
                        .items_center()
                        .child(div().text_sm().text_color(c.text).child("Remove Provisioned AppX Packages"))
                        .child(
                            div()
                                .id("set_prov")
                                .px(px(12.))
                                .py(px(5.))
                                .rounded(px(999.))
                                .bg(if remove_prov { c.accent } else { c.surface_elevated })
                                .text_color(if remove_prov { c.accent_text } else { c.text_muted })
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .cursor(CursorStyle::PointingHand)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.settings.bloatware.remove_provisioned =
                                        !this.state.settings.bloatware.remove_provisioned;
                                    this.state.persist_settings();
                                    cx.notify();
                                }))
                                .child(if remove_prov { "ON" } else { "OFF" }),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .justify_between()
                        .items_center()
                        .child(div().text_sm().text_color(c.text).child("Show Completion Notifications"))
                        .child(
                            div()
                                .id("set_notif")
                                .px(px(12.))
                                .py(px(5.))
                                .rounded(px(999.))
                                .bg(if show_notif { c.accent } else { c.surface_elevated })
                                .text_color(if show_notif { c.accent_text } else { c.text_muted })
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .cursor(CursorStyle::PointingHand)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.settings.optimize.show_completion_notification =
                                        !this.state.settings.optimize.show_completion_notification;
                                    this.state.persist_settings();
                                    cx.notify();
                                }))
                                .child(if show_notif { "ON" } else { "OFF" }),
                        ),
                ),
        )
        .child(
            card(c)
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(div().text_base().font_weight(FontWeight::SEMIBOLD).text_color(c.text).child("System Actions"))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(8.))
                        .child(
                            div()
                                .id("set_restore")
                                .px(px(14.))
                                .py(px(8.))
                                .rounded(px(6.))
                                .bg(c.surface_elevated)
                                .border_1()
                                .border_color(c.border)
                                .text_sm()
                                .text_color(c.text)
                                .cursor(CursorStyle::PointingHand)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    match create_restore_point(None) {
                                        Ok(m) => this.state.set_banner(m, false),
                                        Err(e) => this.state.set_banner(e, true),
                                    }
                                    cx.notify();
                                }))
                                .child("Create System Restore Point"),
                        )
                        .child(
                            div()
                                .id("set_explorer")
                                .px(px(14.))
                                .py(px(8.))
                                .rounded(px(6.))
                                .bg(c.surface_elevated)
                                .border_1()
                                .border_color(c.border)
                                .text_sm()
                                .text_color(c.text)
                                .cursor(CursorStyle::PointingHand)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let out = restart_explorer();
                                    this.state.set_banner(
                                        if out.success { "Restarted Windows Explorer." } else { "Failed to restart Explorer." },
                                        !out.success,
                                    );
                                    cx.notify();
                                }))
                                .child("Restart Explorer"),
                        ),
                ),
        )
        .child(
            card(c)
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c.text)
                        .child(format!("{APP_NAME} v{APP_VERSION} (Rust + GPUI)")),
                )
                .child(div().text_xs().text_color(c.text_muted).child("Free, open-source Windows optimization tool (GPL-3.0)."))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(8.))
                        .child(link_btn("Website", WEBSITE_URL, c))
                        .child(link_btn("GitHub", GITHUB_REPO_URL, c))
                        .child(link_btn("Discord", DISCORD_INVITE_URL, c)),
                ),
        )
}

fn theme_btn(
    label: &'static str,
    theme: AppTheme,
    active: bool,
    c: ThemeColors,
    cx: &mut Context<MainWindow>,
) -> impl IntoElement {
    div()
        .id(gpui::SharedString::from(format!("theme_btn_{label}")))
        .px(px(14.))
        .py(px(7.))
        .rounded(px(6.))
        .bg(if active { c.accent } else { c.surface_elevated })
        .text_color(if active { c.accent_text } else { c.text })
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .cursor(CursorStyle::PointingHand)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.state.settings.app.theme = theme;
            this.state.persist_settings();
            cx.notify();
        }))
        .child(label)
}

fn link_btn(label: &'static str, url: &'static str, c: ThemeColors) -> impl IntoElement {
    div()
        .id(gpui::SharedString::from(format!("link_btn_{label}")))
        .px(px(12.))
        .py(px(6.))
        .rounded(px(6.))
        .bg(c.surface_elevated)
        .border_1()
        .border_color(c.border)
        .text_xs()
        .text_color(c.accent)
        .cursor(CursorStyle::PointingHand)
        .on_click(move |_, _, _| open_url(url))
        .child(label)
}
