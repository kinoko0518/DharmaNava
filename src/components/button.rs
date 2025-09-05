use dioxus::prelude::*;

use crate::components::MAX_WIDTH;

const HIGHLIGHT:&str = "#ccff00ff";
const NORMAL:&str = "#ecececff";

fn gen_button_style(
    is_top:bool,
    is_bottom:bool,
    highlight:bool
) -> String {
    const ROUNDER:i32 = 25;
    const SHARPER:i32 = 10;
    let top_round = || -> i32 {
        if is_top {ROUNDER} else {SHARPER}
    };
    let bottom_round = || -> i32 {
        if is_bottom {ROUNDER} else {SHARPER}
    };
    format!(
        "
            background-color: {};
            color: #000000;
            padding: 15px 30px;
            border: none;
            cursor: pointer;
            font-size: 16px;
            width : {};
            margin: 1px 0;

            border-top-left-radius: {}px;
            border-top-right-radius: {}px;
            border-bottom-right-radius: {}px;
            border-bottom-left-radius: {}px;
        ",
        if highlight {HIGHLIGHT} else {NORMAL},
        MAX_WIDTH,
        top_round(), top_round(),
        bottom_round(), bottom_round()
    )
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
    rsx! {{
        props.options.iter().enumerate().map(|(num, item)| rsx! {
            button {
                style: gen_button_style(
                    num == 0,
                    num == (props.options.len() - 1),
                    props.highlight.contains(&num)
                ),
                key: "{num}",
                onclick: move |_| props.on_click.call(num),
                "{item}"
            }
            br {}
        })
    }}
}