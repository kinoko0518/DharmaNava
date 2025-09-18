use std::vec;

use crate::components::*;
use crate::question_type::*;
use crate::MenuState;
use dioxus::prelude::*;

const FAILED_ICON: Asset = asset!("assets/icons/failed.svg");
const PASSED_ICON: Asset = asset!("assets/icons/passed.svg");

#[component]
pub fn ShowQuestion(question: Question, was_correct: Signal<Option<bool>>) -> Element {
    rsx! {
        match question {
            Question::Optional(o) => if o.select_all {
                rsx! {
                    SelectAll {
                        quest: o.question.clone(),
                        options: o.options.clone(),
                        correct_num: o.correct.clone(),
                        was_correct: was_correct
                    }
                }
            } else {
                rsx! {
                    OptionalQuest {
                        quest: o.question.clone(),
                        options: o.options.clone(),
                        correct_num: o.correct.clone(),
                        was_correct: was_correct
                    }
                }
            },
            Question::Term(t) => if t.answer_all {
                rsx! {
                    TermAll {
                        quest: t.question.clone(),
                        answers: t.answer.clone(),
                        was_correct: was_correct
                    }
                }
            } else {
                rsx! {
                    Term {
                        quest: t.question.clone(),
                        answers: t.answer.clone(),
                        was_correct: was_correct
                    }
                }
            }
            ,
            Question::Descriptive(d) => rsx! {

            }
        }
    }
}

#[component]
pub fn QuestionUI(state: Signal<MenuState>, questions: Signal<Vec<Question>>) -> Element {
    let mut question_num = use_signal::<usize>(|| 0);
    let mut was_correct = use_signal::<Option<bool>>(|| None);
    let mut result = use_signal::<Vec<bool>>(|| vec![]);

    use_effect(move || {
        if let Some(was_result) = was_correct() {
            result.push(was_result);
            was_correct.set(None);
            question_num += 1;
        }
    });

    if let Some(q) = questions.read().get(question_num()) {
        rsx! {
            ShowQuestion {
                question: q.clone(),
                was_correct: was_correct
            }
        }
    } else {
        rsx! {
            h1 {"結果"}
            {
                result.iter().zip(questions.read().iter()).map(
                    |(correction, question)| rsx!{
                        QuestionCorrection {
                            correction: *correction,
                            question: question.clone()
                        }
                    }
                )
            }
            OptionButtons {
                options: [
                    "見直し",
                    "終了",
                ].iter().map(|f| f.to_string()).collect::<Vec<String>>(),
                on_click: move |index| {
                    match index {
                        0 => {
                            *question_num.write() = 0;
                            let failed_questions = result.iter().zip(questions.read().clone()).filter_map(
                                |(correction, question)| {
                                    if !*correction { Some(question) }
                                    else { None }
                                }
                            ).collect::<Vec<Question>>();
                            *questions.write() = failed_questions;
                        },
                        1 => {
                            *state.write() = MenuState::QSelect
                        },
                        _ => {}
                    }
                },
                highlight: vec![]
            }
        }
    }
}

#[component]
fn QuestionCorrection(correction: bool, question: Question) -> Element {
    let q = match &question {
        Question::Optional(o) => &o.question,
        Question::Term(t) => &t.question,
        Question::Descriptive(d) => &d.question,
    };
    let answer_doesnt_exists = "無効な構造：正解が存在しません".to_string();
    let answer = match &question {
        Question::Optional(o) => o
            .correct
            .iter()
            .filter_map(|iter| o.options.get(*iter))
            .next(),
        Question::Descriptive(d) => Some(&d.model_answer),
        Question::Term(t) => t.answer.first(),
    }
    .unwrap_or(&answer_doesnt_exists);
    rsx! {
        div {
            style: "
                display: flex;
                align-items: center;
                gap: 1em;
            ",
            img {
                style: "
                    width: 1.5em;
                    height: 1.5em;
                ",
                src: {if correction {PASSED_ICON} else {FAILED_ICON}}
            },
            div {
                p { "{q}" }
                {
                    if !correction { rsx! { p {"{answer}"} } }
                    else { rsx! {} }
                }
            }
        }
    }
}
