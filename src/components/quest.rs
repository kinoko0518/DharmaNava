use std::vec;

use dioxus::prelude::*;
use crate::components::{button, TextFieldMultiLine, TextFieldSingleLine};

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
    let mut descrived = use_signal(|| String::new());
    rsx! {
        QuestionCotent { cotent: quest }
        TextFieldSingleLine {
            content: descrived
        }
        button::OptionButtons {
            options: vec!["確定".to_string()],
            on_click: move |_| {
                *was_correct.write() = Some(answers.contains(&descrived.read()));
                *descrived.write() = "".to_string();
            },
            highlight: vec![]
        }
    }
}

#[component]
pub fn TermAll(
    quest: String,
    answers: Vec<String>,
    was_correct:Signal<Option<bool>>,
) -> Element {
    let mut descrived = Vec::new();
    for _ in &answers {
        descrived.push(use_signal(|| String::new()));
    }
    rsx! {
        QuestionCotent { cotent: quest }
        TextFieldMultiLine {
            content: descrived.clone()
        }
        button::Button {
            content: "確定".to_string(),
            on_click: move |_| {
                let mut stu_answer:Vec<String> = Vec::new();
                for c in &descrived {
                    let content:String = (&c.read()).to_string();
                    stu_answer.push(content);
                }
                *was_correct.write() = Some({
                    let mut answers_sorted = answers.clone();
                    let mut stu_answers_sorted = stu_answer.clone();

                    answers_sorted.sort();
                    stu_answers_sorted.sort();

                    answers_sorted == stu_answers_sorted
                });
            },
            highlight: false
        }
    }
}