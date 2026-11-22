use gpui_kit::{
    Anchor, App, ClickEvent, IntoElement, ParentElement as _, RenderOnce, Styled as _, Window,
    assets::IconName,
    base::h_flex,
    component::{
        Icon,
        menu::DropdownMenu,
        sidebar::{Sidebar as GPUISidebar, *},
    },
};

use crate::ui::navigation::{Navigate, Screen};

#[derive(IntoElement)]
pub struct Sidebar;

impl Sidebar {
    fn navigation_handler(
        screen: Screen,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + Clone + 'static {
        move |_, window, cx| {
            window.dispatch_action(Box::new(Navigate(screen)), cx);
        }
    }
}

impl RenderOnce for Sidebar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        GPUISidebar::new("sidebar-nav")
            .header(SidebarHeader::new().child("Bowling Tracker"))
            .child(SidebarMenu::new().children(vec![
                    SidebarMenuItem::new("Sessions")
                        .icon(Icon::new(IconName::Gamepad2))
                        .on_click(Self::navigation_handler(Screen::Sessions)),
                    SidebarMenuItem::new("Statistics")
                        .icon(Icon::new(IconName::ChartLine))
                        .on_click(Self::navigation_handler(Screen::Statistics)),
                ]))
            .footer(
                SidebarFooter::new()
                    .child(
                        h_flex()
                            .gap_2()
                            .child(Icon::new(IconName::User))
                            .child("Administrator"),
                    )
                    .dropdown_menu_with_anchor(Anchor::BottomLeft, move |menu, _, _| {
                        menu.menu("Settings", Box::new(Navigate(Screen::Settings)))
                    }),
            )
    }
}
