use dioxus::prelude::*;

use crate::components::MAX_WIDTH;

const EDIT_ICON: Asset = asset!("/assets/icons/edit.svg");

#[component]
pub fn TextFieldSingleLine(
    content: Signal<String>
) -> Element {
    rsx! {
        div {
            style: "
                display: flex;
                align-items: center;
                gap: 0.5em;
            ",
            width: MAX_WIDTH,
            img { 
                src: EDIT_ICON,
                width: "1em",
                height: "1em",
            }
            input {
                value: "{content}",
                oninput: move |event| content.set(event.value()),
                placeholder: "内容がないようです..."
            }
        }
    }
}