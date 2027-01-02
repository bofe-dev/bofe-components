use leptos::ev::MouseEvent;
use leptos::prelude::*;

use crate::enums::{Modifier, Size, Style};

#[component]
pub fn Btn(
    #[prop(optional)] modifiers: Vec<Modifier>,
    #[prop(optional)] size: Option<Size>,
    #[prop(optional)] style: Option<Style>,
    #[prop(optional)] class: &'static str,
    #[prop(into, optional)] disabled: Signal<bool>,
    children: Children,
    #[prop(into, optional)] on_click: Option<Callback<MouseEvent>>,
) -> impl IntoView {
    let modifiers = modifiers
        .iter()
        .map(|modifier| format!("btn-{modifier}"))
        .collect::<Vec<_>>()
        .join(" ");
    let size = size.map_or_default(|size| format!("btn-{size}"));
    let style = style.map_or_default(|style| format!("btn-{style}"));

    view! {
        <button
            class=format!("btn {modifiers} {size} {style} {class}")
            role="button"
            disabled=disabled
            on:click=move |event| {
                if let Some(on_click) = on_click {
                    on_click.run(event);
                }
            }
        >
            {children()}
        </button>
    }
}
