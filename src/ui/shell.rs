use crate::app_state::{AppState, Route};
use crate::common::constants::{APP_NAME, APP_VERSION};
use crate::ui::pages;
use crate::ui::theme::ThemeColors;
use gpui::{div, prelude::*, px, Context, CursorStyle, FontWeight, IntoElement, Render, Window};

pub struct MainWindow {
    pub state: AppState,
}

impl MainWindow {
    pub fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self {
            state: AppState::new(),
        }
    }

    fn nav_item(
        &self,
        id: &'static str,
        label: &'static str,
        route: Route,
        active: bool,
        c: ThemeColors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .id(id)
            .w_full()
            .px(px(12.))
            .py(px(8.))
            .rounded(px(8.))
            .bg(if active { c.surface_elevated } else { c.sidebar_bg })
            .border_l_2()
            .border_color(if active { c.accent } else { c.sidebar_bg })
            .text_sm()
            .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
            .text_color(if active { c.text } else { c.text_muted })
            .cursor(CursorStyle::PointingHand)
            .hover(|el| el.bg(c.surface_hover))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.state.route = route;
                cx.notify();
            }))
            .child(label)
    }
}

impl Render for MainWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = ThemeColors::from_theme(self.state.settings.app.theme);
        let route = self.state.route;
        let banner = self.state.status_banner.clone();

        let body = match route {
            Route::Dashboard => pages::dashboard::render(self, c, cx).into_any_element(),
            Route::Optimize => pages::optimize::render_overview(self, c, cx).into_any_element(),
            Route::OptimizeCategory(cat) => {
                pages::optimize::render_category(self, cat, c, cx).into_any_element()
            }
            Route::Customize => pages::customize::render_overview(self, c, cx).into_any_element(),
            Route::CustomizeCategory(cat) => {
                pages::customize::render_category(self, cat, c, cx).into_any_element()
            }
            Route::Bloatware => pages::bloatware::render(self, c, cx).into_any_element(),
            Route::StartupManager => pages::startup_manager::render(self, c, cx).into_any_element(),
            Route::DiskCleanup => pages::disk_cleanup::render(self, c, cx).into_any_element(),
            Route::ScheduledTasks => pages::scheduled_tasks::render(self, c, cx).into_any_element(),
            Route::Settings => pages::settings::render(self, c, cx).into_any_element(),
        };

        div()
            .flex()
            .flex_row()
            .size_full()
            .bg(c.bg)
            .text_color(c.text)
            .child(
                // Left Navigation Sidebar
                div()
                    .w(px(230.))
                    .h_full()
                    .bg(c.sidebar_bg)
                    .border_r_1()
                    .border_color(c.border)
                    .p(px(14.))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .px(px(8.))
                                    .pb(px(16.))
                                    .child(
                                        div()
                                            .text_lg()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(c.accent)
                                            .child(APP_NAME),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(c.text_muted)
                                            .child(format!("v{APP_VERSION} • Rust + GPUI")),
                                    ),
                            )
                            .child(self.nav_item("nav_dash", "Dashboard", Route::Dashboard, route == Route::Dashboard, c, cx))
                            .child(self.nav_item(
                                "nav_opt",
                                "Optimize",
                                Route::Optimize,
                                matches!(route, Route::Optimize | Route::OptimizeCategory(_)),
                                c,
                                cx,
                            ))
                            .child(self.nav_item(
                                "nav_cust",
                                "Customize",
                                Route::Customize,
                                matches!(route, Route::Customize | Route::CustomizeCategory(_)),
                                c,
                                cx,
                            ))
                            .child(div().h(px(12.)))
                            .child(
                                div()
                                    .px(px(12.))
                                    .pb(px(4.))
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(c.text_muted)
                                    .child("TOOLS"),
                            )
                            .child(self.nav_item("nav_bloat", "Bloatware", Route::Bloatware, route == Route::Bloatware, c, cx))
                            .child(self.nav_item("nav_startup", "Startup Manager", Route::StartupManager, route == Route::StartupManager, c, cx))
                            .child(self.nav_item("nav_clean", "Disk Cleanup", Route::DiskCleanup, route == Route::DiskCleanup, c, cx))
                            .child(self.nav_item("nav_tasks", "Scheduled Tasks", Route::ScheduledTasks, route == Route::ScheduledTasks, c, cx)),
                    )
                    .child(self.nav_item("nav_settings", "Settings", Route::Settings, route == Route::Settings, c, cx)),
            )
            .child(
                // Right Content Area
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .children(banner.map(|(msg, is_err)| {
                        div()
                            .w_full()
                            .px(px(24.))
                            .py(px(10.))
                            .bg(if is_err { c.danger_bg } else { c.success_bg })
                            .border_b_1()
                            .border_color(c.border)
                            .flex()
                            .flex_row()
                            .justify_between()
                            .items_center()
                            .text_sm()
                            .text_color(if is_err { c.risky } else { c.safe })
                            .child(msg)
                            .child(
                                div()
                                    .id("banner_dismiss")
                                    .px(px(8.))
                                    .cursor(CursorStyle::PointingHand)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.status_banner = None;
                                        cx.notify();
                                    }))
                                    .child("✕"),
                            )
                    }))
                    .child(
                        div()
                            .id("main_scroll_area")
                            .flex_1()
                            .overflow_y_scroll()
                            .p(px(24.))
                            .child(body),
                    ),
            )
    }
}
