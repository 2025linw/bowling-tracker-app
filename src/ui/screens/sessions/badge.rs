use gpui_kit::{
    App, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window, div,
    relative, rgb,
};

#[derive(IntoElement)]
pub struct Badge {
    label: SharedString,
    value: SharedString,
}

impl Badge {
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            label: SharedString::new(""),
            value: value.into(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();

        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .p_1()
            .border_1()
            .border_color(rgb(0x000000))
            .rounded_md()
            .flex()
            .flex_col()
            .items_center()
            .child(div().flex_basis(relative(0.1)).text_xs().child(self.label))
            .child(div().flex_basis(relative(0.9)).text_xl().child(self.value))
    }
}
