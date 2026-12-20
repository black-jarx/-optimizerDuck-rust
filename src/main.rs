#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code)]

mod app_state;
mod common;
mod domain;
mod services;
mod ui;

use common::constants::{APP_NAME, APP_VERSION};
use gpui::{
    px, size, App, AppContext, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions,
};
use ui::shell::MainWindow;

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1220.), px(780.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(format!("{APP_NAME} v{APP_VERSION}").into()),
                appears_transparent: false,
                traffic_light_position: None,
            }),
            ..Default::default()
        };

        cx.open_window(options, |window, cx| cx.new(|cx| MainWindow::new(window, cx)))
            .expect("Failed to open optimizerDuck window");
        cx.activate(true);
    });
}
