use std::vec;

use dioxus::prelude::*;
use crate::question_type::*;
use crate::components::*;
use crate::MenuState;

#[component]
pub fn QuestionUI(
    state: Signal<MenuState>,
    questions:Vec<Question>
) -> Element {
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

    if let Some(q) = questions.get(question_num()) {
        match q {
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
            Question::Term(t) => rsx! {
                Term {
                    quest: t.question.clone(),
                    answers: t.answer.clone(),
                    was_correct: was_correct
                }
            },
            Question::Descriptive(d) => rsx! {
                
            }
        }
    } else {
        rsx! {
            h1 {"結果"}    
            {
                result.iter().zip(questions).enumerate().map(
                    |(num, (correction, question))| {
                        let q = match question {
                            Question::Optional(o) => o.question,
                            Question::Term(t) => t.question,
                            Question::Descriptive(d) => d.question
                        };
                        let was_correct = if *correction {
                            "✅正解"
                        } else {
                            "💀💀デス不正解💀💀"
                        };
                        rsx! {
                            "{num}. {q} - {was_correct}"
                            br {}
                        }
                    }
                )
            }
            OptionButtons {
                options: vec!["戻る".to_string()],
                on_click: move |_| {
                    *state.write() = MenuState::QSelect;
                },
                highlight: vec![]
            }
        }
    }
}