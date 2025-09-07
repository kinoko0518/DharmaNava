use dioxus::prelude::*;

use crate::components::{
    HEIGHT, HIGHLIGHT, SPACING,
    NORMAL, ROUNDER, SHARPER
};

#[component]
pub fn GenButton(
    content: String,
    round_top: bool,
    round_bottom: bool,
    highlight:bool,
    on_click: EventHandler<usize>,
    index:usize
) -> Element {
    const FONT_SIZE:usize = 16;
    const H_PADDING:usize = HEIGHT - FONT_SIZE;

    let background_colour = if highlight {HIGHLIGHT} else {NORMAL};

    let top_round = if round_top {ROUNDER} else {SHARPER};
    let bottom_round = if round_bottom {ROUNDER} else {SHARPER};

    rsx! {
        button {
            style: "
                background-color: {background_colour};
                color: #000000;
                padding: {H_PADDING}px 30px;
                border: none;
                cursor: pointer;
                font-size: {FONT_SIZE}px;
                width : 100%;
                margin: 1px 0;

                border-top-left-radius: {top_round}px;
                border-top-right-radius: {top_round}px;
                border-bottom-right-radius: {bottom_round}px;
                border-bottom-left-radius: {bottom_round}px;
            ",
            key: "{index}",
            onclick: move |_| on_click.call(index),
            "{content}"
        }
        br {}
    }
}

#[derive(Props, PartialEq, Clone)]
pub struct OptionButtonsProps {
    options: Vec<String>,
    on_click: EventHandler<usize>,
    highlight: Vec<usize>
}

#[component]
pub fn OptionButtons(
    props: OptionButtonsProps
) -> Element {
    rsx! {
        div {
            style: "
                margin: {SPACING}px
            ",
            {
                props.options.iter().enumerate().map(|(index, content)| rsx! {
                    GenButton {
                        content: content,
                        round_top: index == 0,
                        round_bottom: index == (props.options.len() - 1),
                        highlight: props.highlight.contains(&index),
                        on_click: props.on_click,
                        index: index
                    }
                })
            }
        }
    }
}

#[component]
pub fn Button(
    content: String,
    on_click: EventHandler<usize>,
    highlight:bool
) -> Element {
    rsx! {
        div {
            style: "
                margin: {SPACING}px
            ",
            GenButton {
                content: content,
                round_top: true,
                round_bottom: true,
                highlight: highlight,
                on_click: on_click,
                index: 0
            }
        }
    }
}