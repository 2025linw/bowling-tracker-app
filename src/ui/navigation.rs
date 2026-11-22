use gpui_kit::Action;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Sessions,
    Session(Uuid),
    Statistics,
    Settings,
}

#[derive(Debug, Clone, PartialEq, Eq, Action)]
#[action(namespace = navigation, no_json)]
pub struct Navigate(pub Screen);
