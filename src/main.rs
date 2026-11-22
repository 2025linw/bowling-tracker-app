mod db;
mod models;
mod repository;
mod ui;

mod app;

use gpui_kit::{assets::AllAssets, *};

use app::MainApp;

use crate::{app::AppConfig, db::DBConn, repository::BowlingRepository};

fn main() {
    let db_conn = DBConn::connect().expect("Failed to initialize database");

    let config = AppConfig {
        bowling_repo: BowlingRepository::new(db_conn),
    };

    application().with_assets(AllAssets).run(|cx: &mut App| {
        init(cx);

        let bounds = Bounds::centered(None, size(px(1280.), px(720.)), cx);

        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Maximized(bounds)),
                ..Default::default()
            },
            |window, cx| cx.new(|cx| MainApp::new(window, cx, config)),
        )
        .expect("Failed to open window");
    });
}
