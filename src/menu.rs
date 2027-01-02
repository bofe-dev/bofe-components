use leptos::prelude::*;

use crate::enums::Direction;

/// Reference: <https://daisyui.com/components/menu>
#[component]
pub fn Menu(
    #[prop(optional)] direction: Option<Direction>,
    #[prop(optional)] class: &'static str,
    children: Children,
) -> impl IntoView {
    let direction = direction.map_or_default(|direction| format!("menu-{direction}"));

    view! {
        <ul class=format!("menu {direction} {class}") role="menu">
            {children()}
        </ul>
    }
}

#[component]
pub fn Menubar(#[prop(optional)] class: &'static str, children: Children) -> impl IntoView {
    view! { <div class=format!("menubar {class}")>{children()}</div> }
}
