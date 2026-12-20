use crate::services::scheduled_task::{delete_task, list_scheduled_tasks, set_task_enabled};
use crate::ui::components::{badge, card, page_header};
use crate::ui::shell::MainWindow;
use crate::ui::theme::ThemeColors;
use gpui::{div, prelude::*, px, Context, CursorStyle, FontWeight, IntoElement};

pub fn render(win: &MainWindow, c: ThemeColors, cx: &mut Context<MainWindow>) -> impl IntoElement {
    let s = &win.state;
    let only_disabled = s.tasks_filter_disabled_only;
    let tasks: Vec<_> = s
        .scheduled_tasks
        .iter()
        .filter(|t| !only_disabled || !t.enabled)
        .take(150)
        .cloned()
        .collect();

    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(page_header(
            "Scheduled Tasks",
            "Inspect, enable/disable, or delete Windows scheduled tasks.",
            c,
        ))
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(8.))
                .child(
                    div()
                        .id("tasks_scan")
                        .px(px(14.))
                        .py(px(8.))
                        .rounded(px(6.))
                        .bg(c.accent)
                        .text_color(c.accent_text)
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .cursor(CursorStyle::PointingHand)
                        .on_click(cx.listener(|this, _, _, cx| {
                            let list = list_scheduled_tasks();
                            let count = list.len();
                            this.state.scheduled_tasks = list;
                            this.state.tasks_scanned = true;
                            this.state.set_banner(format!("Loaded {count} scheduled tasks."), false);
                            cx.notify();
                        }))
                        .child("Refresh Tasks"),
                )
                .child(
                    div()
                        .id("tasks_filter")
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(6.))
                        .bg(if only_disabled { c.surface_elevated } else { c.surface })
                        .border_1()
                        .border_color(if only_disabled { c.accent } else { c.border })
                        .text_sm()
                        .text_color(if only_disabled { c.accent } else { c.text })
                        .cursor(CursorStyle::PointingHand)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.tasks_filter_disabled_only = !this.state.tasks_filter_disabled_only;
                            cx.notify();
                        }))
                        .child(if only_disabled { "Showing Disabled Only" } else { "Show All Tasks" }),
                ),
        )
        .child(if !s.tasks_scanned {
            card(c)
                .child(div().text_sm().text_color(c.text_muted).child("Click 'Refresh Tasks' to query Windows Task Scheduler."))
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .children(tasks.into_iter().enumerate().map(|(idx, task)| {
                    let path_toggle = task.path.clone();
                    let path_del = task.path.clone();
                    let enabled = task.enabled;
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
                                        .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(c.text).child(task.name))
                                        .child(badge(task.state, if enabled { c.safe } else { c.text_muted }, c.bg)),
                                )
                                .child(div().text_xs().text_color(c.text_muted).child(task.path)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(px(6.))
                                .child(
                                    div()
                                        .id(("task_tog", idx))
                                        .px(px(10.))
                                        .py(px(5.))
                                        .rounded(px(6.))
                                        .bg(c.surface_elevated)
                                        .text_color(c.text)
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .cursor(CursorStyle::PointingHand)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            match set_task_enabled(&path_toggle, !enabled) {
                                                Ok(()) => {
                                                    this.state.scheduled_tasks = list_scheduled_tasks();
                                                    this.state.set_banner(format!("Task {}: {path_toggle}", if !enabled { "enabled" } else { "disabled" }), false);
                                                }
                                                Err(e) => this.state.set_banner(e, true),
                                            }
                                            cx.notify();
                                        }))
                                        .child(if enabled { "Disable" } else { "Enable" }),
                                )
                                .child(
                                    div()
                                        .id(("task_del", idx))
                                        .px(px(10.))
                                        .py(px(5.))
                                        .rounded(px(6.))
                                        .bg(c.danger_bg)
                                        .text_color(c.risky)
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .cursor(CursorStyle::PointingHand)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            match delete_task(&path_del) {
                                                Ok(()) => {
                                                    this.state.scheduled_tasks = list_scheduled_tasks();
                                                    this.state.set_banner(format!("Deleted task: {path_del}"), false);
                                                }
                                                Err(e) => this.state.set_banner(e, true),
                                            }
                                            cx.notify();
                                        }))
                                        .child("Delete"),
                                ),
                        )
                }))
                .into_any_element()
        })
}
