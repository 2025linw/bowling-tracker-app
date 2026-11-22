mod badge;
mod session_card;

use gpui_kit::{
    Context, IntoElement, ParentElement as _, Render, Styled as _, Window, component::button::*,
    div,
};

use crate::{models::SessionSummary, repository::BowlingRepository};

use session_card::SessionCard;

pub struct SessionsScreen {
    bowling_repo: BowlingRepository,

    sessions: Vec<SessionSummary>,
}

impl SessionsScreen {
    pub fn new(bowling_repo: BowlingRepository) -> Self {
        let sessions = bowling_repo
            .get_all_sessions()
            .expect("Failed to load sessions");

        Self {
            bowling_repo,
            sessions,
        }
    }
}

impl Render for SessionsScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(
                Button::new("add-session-button")
                    .label("Add New Session")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.bowling_repo
                            .create_session()
                            .expect("Failed to create session");

                        this.sessions = this
                            .bowling_repo
                            .get_all_sessions()
                            .expect("Failed to load sessions");

                        cx.notify();
                    })),
            )
            .child(
                div()
                    .p_5()
                    .w_full()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap_4()
                    .children(
                        self.sessions
                            .iter()
                            .map(|session| SessionCard::new(session.clone())),
                    ),
            )
    }
}
