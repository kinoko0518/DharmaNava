use std::{fs::read_dir, path::*, vec};

use dioxus::prelude::*;

use crate::{components::button::OptionButtons, question_type::*, MenuState};

#[component]
pub fn QSelection(
    state: Signal<MenuState>,
    selected: Signal<Vec<Question>>
) -> Element {
    if let Ok(path) = std::env::current_exe() {
        let root_dir:PathBuf = if cfg!(debug_assertions) {
            PathBuf::from("/home/kinokovs/Desktop/Questions/")
        } else {
            path.parent().unwrap_or(&path).to_path_buf()
        };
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
                    OptionButtons {
                        options: ok_files
                            .iter().map(|ok| ok.title.clone())
                            .collect::<Vec<String>>(),
                        on_click: move |index| {
                            *selected.write() = ok_files
                                .get(index)
                                .and_then(|q:&QuestionSet| Some(q.questions.clone()))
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