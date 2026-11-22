use gpui_kit::{
    App, ClickEvent, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, StatefulInteractiveElement as _, Styled as _, Window, div, px, rgb,
};
use jiff::tz::TimeZone;

use crate::{models::SessionSummary, ui::navigation::{Navigate, Screen}};

use super::badge::Badge;

const MIN_WIDTH: f32 = 450.;

#[derive(IntoElement)]
pub struct SessionCard {
    summary: SessionSummary,
}

impl SessionCard {
    pub fn new(summary: SessionSummary) -> Self {
        Self { summary }
    }

    fn navigation_handler(
        screen: Screen,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + Clone + 'static {
        move |_, window, cx| {
            window.dispatch_action(Box::new(Navigate(screen)), cx);
        }
    }
}

impl RenderOnce for SessionCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .id(self.summary.id)
            .flex_basis(px(MIN_WIDTH))
            .flex_grow(1.)
            .min_w(px(MIN_WIDTH))
            .p_2()
            .border_1()
            .border_color(rgb(0x000000))
            .rounded_md()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .on_click(Self::navigation_handler(Screen::Session(self.summary.id)))
            .child(
                self.summary
                    .played_at
                    .to_zoned(TimeZone::system())
                    .strftime("%-m/%-d/%Y %-H:%-M %p")
                    .to_string(),
            )
            .child(
                div()
                    .grid()
                    .grid_cols(4)
                    .gap_2()
                    .child(Badge::new(self.summary.game_count.to_string()).label("Games"))
                    .child(Badge::new(self.summary.total_score.to_string()).label("Total"))
                    .child(Badge::new(self.summary.average_score.to_string()).label("Avg"))
                    .child(Badge::new(self.summary.high_score.to_string()).label("High")),
            )
    }
}
