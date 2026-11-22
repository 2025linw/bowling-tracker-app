use gpui_kit::{
    AppContext, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Styled as _, Window, div, rgb,
};

use crate::{
    repository::BowlingRepository,
    ui::{
        components::Sidebar,
        navigation::{Navigate, Screen},
        screens::SessionsScreen,
    },
};

pub struct AppConfig {
    pub bowling_repo: BowlingRepository,
}

pub struct MainApp {
    focus_handle: FocusHandle,

    screen: Screen,

    sessions_screen: Entity<SessionsScreen>,
}

impl MainApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>, config: AppConfig) -> Self {
        let AppConfig { bowling_repo } = config;

        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);

        let sessions_screen = cx.new(|_| SessionsScreen::new(bowling_repo.clone()));

        Self {
            focus_handle,
            screen: Screen::Sessions,
            sessions_screen,
        }
    }

    pub fn navigate(&mut self, action: &Navigate, _window: &mut Window, cx: &mut Context<Self>) {
        self.screen = action.0;

        cx.notify();
    }
}

impl Render for MainApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = match self.screen {
            Screen::Sessions => self.sessions_screen.clone().into_any_element(),
            Screen::Session(id) => todo!(),
            Screen::Statistics => div().child("Statistics").into_any_element(),
            Screen::Settings => div().child("Settings").into_any_element(),
        };

        div()
            .size_full()
            .flex()
            .flex_row()
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::navigate))
            .child(Sidebar)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .bg(rgb(0xffffff))
                    .child(content),
            )
    }
}
