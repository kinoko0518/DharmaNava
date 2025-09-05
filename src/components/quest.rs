use std::vec;

use dioxus::prelude::*;
use crate::components::{button, TextFieldSingleLine};

#[component]
pub fn QuestionCotent(
    cotent: String
) -> Element {
    rsx! {
        p {
            style: "
                font-weight: bold;
                font-size : 16pt;
            ",
            "Q. {cotent}"
        }
    }
}

#[component]
pub fn OptionalQuest(
    quest: String,
    options: Vec<String>,
    correct_num: Vec<usize>,
    was_correct:Signal<Option<bool>>,
) -> Element {
    rsx! {
        QuestionCotent { cotent: quest }
        button::OptionButtons {
            options: options,
            on_click: move |index:usize| {
                *was_correct.write() = Some(correct_num.contains(&index));
            },
            highlight: Vec::new()
        }
    }
}

#[component]
pub fn SelectAll(
    quest: String,
    options: Vec<String>,
    correct_num: Vec<usize>,
    was_correct:Signal<Option<bool>>,
) -> Element {
    let mut selected = use_signal(
        || (0..options.len()).map(
            |f| (f, false)
        ).collect::<Vec<(usize, bool)>>()
    );
    let selected_options = selected
        .iter()
        .filter(|f| f.1)
        .map(|f| f.0)
        .collect::<Vec<usize>>();

    rsx! {
        QuestionCotent { cotent: quest }
        button::OptionButtons {
            options: options,
            on_click: move |index:usize| {
                if let Some(mut s) = selected.get_mut(index) {
                    *s = (index, !s.1);
                }
            },
            highlight: selected_options.clone()
        }
        button::OptionButtons {
            options: vec!["確定".to_string()],
            on_click: move |_| {
                *was_correct.write() = Some(selected_options == correct_num)
            },
            highlight: vec![]
        }
    }
}

#[component]
pub fn Term(
    quest: String,
    answers: Vec<String>,
    was_correct:Signal<Option<bool>>,
) -> Element {
    let descrived = use_signal(|| String::new());
    rsx! {
        QuestionCotent { cotent: quest }
        TextFieldSingleLine {
            content: descrived
        }
        button::OptionButtons {
            options: vec!["確定".to_string()],
            on_click: move |_| {
                *was_correct.write() = Some(answers.contains(&descrived.read()))
            },
            highlight: vec![]
        }
    }
}