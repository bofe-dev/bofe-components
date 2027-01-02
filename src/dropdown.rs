use leptos::prelude::*;

use crate::enums::Alignment;

#[component]
pub fn Dropdown(
    #[prop(optional)] alignment: Option<Alignment>,
    #[prop(optional)] class: &'static str,
    children: Children,
) -> impl IntoView {
    let alignment = alignment.map_or_default(|alignment| format!("dropdown-{alignment}"));

    view! { <div class=format!("dropdown {alignment} {class}")>{children()}</div> }
}

#[component]
pub fn DropdownContent(#[prop(optional)] class: &'static str, children: Children) -> impl IntoView {
    view! { <div class=format!("dropdown-content {class}")>{children()}</div> }
}
