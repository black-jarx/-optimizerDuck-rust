use crate::app_state::Route;
use crate::common::format::{format_kb_to_gb, format_relative_time};
use crate::domain::models::{DeviceKind, VbsState};
use crate::services::restore_point::create_restore_point;
use crate::ui::components::{card, page_header, stat_card};
use crate::ui::shell::MainWindow;
use crate::ui::theme::ThemeColors;
use gpui::{div, prelude::*, px, Context, CursorStyle, FontWeight, IntoElement};

pub fn render(win: &MainWindow, c: ThemeColors, cx: &mut Context<MainWindow>) -> impl IntoElement {
    let s = &win.state;
    let info = &s.sysinfo;
    let total_opts = s.optimizations.len();
    let applied = s.applied_count();
    let optimal = s.optimal_count();

    let gpu_text = if info.gpus.is_empty() {
        "No GPU detected".to_string()
    } else {
        info.gpus.iter().map(|g| g.name.as_str()).collect::<Vec<_>>().join(" • ")
    };

    let device_label = match info.device_kind {
        DeviceKind::Laptop => "Laptop",
        DeviceKind::Desktop => "Desktop",
        DeviceKind::Unknown => "Unknown",
    };

    let hvci_label = match info.memory_integrity {
        VbsState::Enabled => "Enabled",
        VbsState::Disabled => "Disabled",
        VbsState::Unknown => "Unknown",
    };

    let recent_history = s.history.iter().take(6).cloned().collect::<Vec<_>>();

    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(page_header(
            s.i18n.t("Dashboard.Header.Title").to_string(),
            format!(
                "{} — {} {} (Build {})",
                info.hostname, info.os_name, info.os_version, info.os_build
            ),
            c,
        ))
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(12.))
                .child(stat_card("Applied Optimizations", format!("{applied} / {total_opts}"), c.accent, c))
                .child(stat_card("Already Optimal", format!("{optimal}"), c.safe, c))
                .child(stat_card("Memory (RAM)", format_kb_to_gb(info.total_ram_kb), c.info, c))
                .child(stat_card("Device Type", device_label, c.text, c)),
        )
        .child(
            card(c)
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(div().text_base().font_weight(FontWeight::SEMIBOLD).text_color(c.text).child("System Hardware"))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .text_sm()
                        .child(info_row("CPU", format!("{} ({} threads)", info.cpu_name, info.cpu_cores), c))
                        .child(info_row("GPU", gpu_text, c))
                        .child(info_row("Architecture", info.os_arch.clone(), c))
                        .child(info_row("Memory Integrity (HVCI)", hvci_label.to_string(), c))
                        .child(info_row("Windows Recall", if info.recall_installed { "Installed" } else { "Not Installed" }.to_string(), c))
                        .child(info_row("Language Pack", format!("{} ({} keys)", s.settings.app.language, s.i18n.key_count()), c)),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(12.))
                .child(
                    div()
                        .id("dash_btn_optimize")
                        .px(px(16.))
                        .py(px(10.))
                        .rounded(px(8.))
                        .bg(c.accent)
                        .text_color(c.accent_text)
                        .font_weight(FontWeight::SEMIBOLD)
                        .cursor(CursorStyle::PointingHand)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.route = Route::Optimize;
                            cx.notify();
                        }))
                        .child("Open Optimizations"),
                )
                .child(
                    div()
                        .id("dash_btn_customize")
                        .px(px(16.))
                        .py(px(10.))
                        .rounded(px(8.))
                        .bg(c.surface_elevated)
                        .border_1()
                        .border_color(c.border)
                        .text_color(c.text)
                        .font_weight(FontWeight::MEDIUM)
                        .cursor(CursorStyle::PointingHand)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.route = Route::Customize;
                            cx.notify();
                        }))
                        .child("Customize Windows"),
                )
                .child(
                    div()
                        .id("dash_btn_restore")
                        .px(px(16.))
                        .py(px(10.))
                        .rounded(px(8.))
                        .bg(c.surface_elevated)
                        .border_1()
                        .border_color(c.border)
                        .text_color(c.text)
                        .font_weight(FontWeight::MEDIUM)
                        .cursor(CursorStyle::PointingHand)
                        .on_click(cx.listener(|this, _, _, cx| {
                            match create_restore_point(None) {
                                Ok(msg) => this.state.set_banner(msg, false),
                                Err(err) => this.state.set_banner(err, true),
                            }
                            cx.notify();
                        }))
                        .child("Create Restore Point"),
                )
                .child(
                    div()
                        .id("dash_btn_refresh")
                        .px(px(16.))
                        .py(px(10.))
                        .rounded(px(8.))
                        .bg(c.surface_elevated)
                        .border_1()
                        .border_color(c.border)
                        .text_color(c.text)
                        .font_weight(FontWeight::MEDIUM)
                        .cursor(CursorStyle::PointingHand)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.refresh_optimization_states();
                            this.state.refresh_customize_states();
                            this.state.set_banner("Refreshed system state and optimization probes.", false);
                            cx.notify();
                        }))
                        .child("Refresh State"),
                ),
        )
        .child(
            card(c)
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(div().text_base().font_weight(FontWeight::SEMIBOLD).text_color(c.text).child("Recent Activity"))
                .children(if recent_history.is_empty() {
                    vec![div()
                        .text_sm()
                        .text_color(c.text_muted)
                        .child("No optimization runs recorded yet.")
                        .into_any_element()]
                } else {
                    recent_history
                        .into_iter()
                        .map(|h| {
                            div()
                                .flex()
                                .flex_row()
                                .justify_between()
                                .py(px(4.))
                                .border_b_1()
                                .border_color(c.border)
                                .text_sm()
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .child(div().text_color(c.text).font_weight(FontWeight::MEDIUM).child(h.optimization_key))
                                        .child(div().text_xs().text_color(c.text_muted).child(h.summary)),
                                )
                                .child(div().text_xs().text_color(c.text_muted).child(format_relative_time(h.timestamp)))
                                .into_any_element()
                        })
                        .collect()
                }),
        )
}

fn info_row(label: &str, value: String, c: ThemeColors) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .justify_between()
        .py(px(2.))
        .child(div().text_color(c.text_muted).child(label.to_string()))
        .child(div().text_color(c.text).font_weight(FontWeight::MEDIUM).child(value))
}
