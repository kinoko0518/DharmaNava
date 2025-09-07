use std::{fs::read_dir, path::*, vec};

use dioxus::prelude::*;

use crate::{components::{button::OptionButtons, Button}, question_type::{self, *}, MenuState};
use rand::{seq::SliceRandom, rng};

#[component]
pub fn QSelection(
    state: Signal<MenuState>,
    selected: Signal<Vec<Question>>
) -> Element {
    if let Ok(path) = std::env::current_exe() {
        let root_dir:PathBuf = if cfg!(debug_assertions) {
            PathBuf::from("C:/Users/k0use1/OneDrive/デスクトップ/Questions")
        } else {
            path.parent().unwrap_or(&path).to_path_buf()
        };
        let mut rng = rng();

        match read_dir(root_dir) {
            Ok(o) => {
                let ok_files = o
                    .filter_map(|res| res.ok())
                    .map(|dir_entry| std::fs::read_to_string(dir_entry.path()))
                    .filter_map(|content| content.ok())
                    .map(|content| toml::from_str::<QuestionSet>(content.as_str()))
                    .filter_map(|question| question.ok())
                    .collect::<Vec<QuestionSet>>();
                rsx! {
                    {if cfg!(debug_assertions) {
                        rsx! {
                            Button {
                                content: "テンプレートを生成".to_string(),
                                on_click: move |_| {
                                    println!("{}", toml::to_string(&question_type::QuestionSet {
                                        title: "Template".to_string(),
                                        subject: "Template".to_string(),
                                        author: "Author".to_string(),
                                        questions: vec![
                                            question_type::Question::Optional(
                                                OptionalQuestion {
                                                    question: "Question".to_string(),
                                                    options: vec!["Option 1".to_string()],
                                                    correct: vec![0],
                                                    select_all: false
                                                }
                                            )
                                        ]
                                    }).unwrap())
                                },
                                highlight: false
                            }
                        }
                    } else {
                        rsx! {}
                    }}
                    OptionButtons {
                        options: ok_files
                            .iter().map(|ok| ok.title.clone())
                            .collect::<Vec<String>>(),
                        on_click: move |index| {
                            *selected.write() = ok_files
                                .get(index)
                                .and_then(|q:&QuestionSet| Some({
                                    let mut shuffling = q.questions.clone();
                                    shuffling.shuffle(&mut rng);
                                    shuffling
                                }))
                                .unwrap_or(vec![]);
                            *state.write() = MenuState::Question;
                        },
                        highlight: vec![]
                    }
                }
            },
            Err(e) => {
                rsx! {
                    "問題取得エラー：ディレクトリは読み取りが許可されていないか、破損してるか、存在しません。\n詳細：{e}"
                }
            }
        }
    } else {
        rsx! {
            "エラー：カレントディレクトリの取得に失敗しました。"
        }
    }
}