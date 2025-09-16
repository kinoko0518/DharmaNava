use crate::views::{editor, q_selection, question, setting_menu};
use dioxus::prelude::*;

mod components;
mod question_type;
mod setting;
mod views;

use question_type::*;

fn main() {
    dioxus::launch(App);
}

#[derive(Clone)]
enum MenuState {
    QSelect,
    Question,
    QEditor,
}

#[component]
fn App() -> Element {
    let state = use_signal(|| MenuState::QSelect);
    let state_readable = state.read().clone();
    let selected_question = use_signal::<Vec<Question>>(|| vec![]);

    rsx! {
        document::Stylesheet {
            href: asset!("/assets/styling/display.css")
        }
        div {
            class: "content-wrapper",
            {
                match state_readable {
                    MenuState::QSelect => rsx! {
                        h1 {"問題選択"}
                        setting_menu::Setting {}
                        q_selection::QSelection {
                            state: state,
                            selected: selected_question
                        }
                    },
                    MenuState::Question => rsx! {
                        question::QuestionUI {
                            state: state,
                            questions: selected_question
                        }
                    },
                    MenuState::QEditor => rsx! {
                        editor::QEditor {

                        }
                    }
                }
            }
        }
    }
}
