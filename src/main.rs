use crate::views::{q_selection, question};
use dioxus::prelude::*;

mod components;
mod views;
mod question_type;

use question_type::*;

fn main() {
    dioxus::launch(App);
}

#[derive(Clone)]
enum MenuState {
    QSelect,
    Question,
}

#[component]
fn App() -> Element {
    let state = use_signal(|| MenuState::QSelect);
    let state_readable = state.read().clone();
    let selected_question = use_signal::<Vec<Question>>(|| vec![]);

    match state_readable {
        MenuState::QSelect => rsx! {
            h1 {"問題選択"}
            q_selection::QSelection {
                state: state,
                selected: selected_question
            }
        },
        MenuState::Question => rsx! {
            question::QuestionUI {
                state: state,
                questions: selected_question.read().clone()
            }
        }
    }
}