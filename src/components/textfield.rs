use dioxus::prelude::*;

use crate::components::{
    MAX_WIDTH, HEIGHT,
    NORMAL, SPACING,
    ROUNDER, SHARPER
};

const EDIT_ICON: Asset = asset!("/assets/icons/edit.svg");

#[component]
fn GenTextField(
    content: Signal<String>,
    round_top: bool,
    round_bottom: bool,
) -> Element {
    const TEXT_SIZE:usize = 16;
    const ICON_SIZE:usize = 20;

    const TEXT_V_PADDING:usize = HEIGHT - TEXT_SIZE - 1;
    const TEXT_H_PADDING:usize = 30;

    const ICON_V_PADDING:usize = HEIGHT - ICON_SIZE;
    const ICON_H_PADDING:usize = 15;

    let top_round:usize = if round_top {ROUNDER} else {SHARPER};
    let bottom_round:usize = if round_bottom {ROUNDER} else {SHARPER};

    rsx! {
        div {
            style: "
                display: flex;
                align-items: center;
                gap: 2px;
                margin: 2px;
            ",
            width: MAX_WIDTH,
            div {
                style: "
                    background-color: {NORMAL};
                    padding: {ICON_V_PADDING}px {ICON_H_PADDING}px;

                    border-top-left-radius: {top_round}px;
                    border-top-right-radius: {SHARPER}px;
                    border-bottom-right-radius: {SHARPER}px;
                    border-bottom-left-radius: {bottom_round}px;
                ",
                img {
                    style: "
                        filter: brightness(0)
                    ",
                    src: EDIT_ICON,
                    width: "{ICON_SIZE}px",
                    height: "{ICON_SIZE}px",
                }
            }
            input {
                style: "
                    background-color: {NORMAL};
                    border: none;
                    padding: {TEXT_V_PADDING}px {TEXT_H_PADDING}px;
                    font-size: {TEXT_SIZE}px;
                    width: 100%;

                    border-top-left-radius: {SHARPER}px;
                    border-top-right-radius: {top_round}px;
                    border-bottom-right-radius: {bottom_round}px;
                    border-bottom-left-radius: {SHARPER}px;
                ",
                value: "{content}",
                oninput: move |event| content.set(event.value()),
                placeholder: "内容がないようです..."
            }
        }
    }
}

#[component]
pub fn TextFieldSingleLine(
    content: Signal<String>
) -> Element {
    rsx! {
        div {
            style: "
                margin: {SPACING}px
            ",
            GenTextField {
                content: content,
                round_top: true,
                round_bottom: true,
            }
        }
    }
}

#[component]
pub fn TextFieldMultiLine(
    content: Vec<Signal<String>>
) -> Element {
    rsx! {
        div {
            style: "
                margin: {SPACING}px
            ",
            {
                content.iter().enumerate().map(|(index, c)| rsx! {
                    GenTextField {
                        content: *c,
                        round_top: index == 0,
                        round_bottom: index == (content.len() - 1),
                    }
                    
                })
            }
        }
    }
}