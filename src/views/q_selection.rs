use std::{fs::read_dir, path::*, vec};

use dioxus::prelude::*;

use crate::{
    components::{button::OptionButtons, Button},
    question_type::{self, *},
    MenuState,
};
use rand::{rng, seq::SliceRandom};
const EMBEBBED: [&str; 5] = [
    include_str!("../../assets/questions/practice.toml"),
    include_str!("../../assets/questions/アリストテレス哲学.toml"),
    include_str!("../../assets/questions/キリスト教 - 成り立ち.toml"),
    include_str!("../../assets/questions/ソクラテス哲学.toml"),
    include_str!("../../assets/questions/プラトン哲学.toml"),
];

#[component]
pub fn QSelection(state: Signal<MenuState>, selected: Signal<Vec<Question>>) -> Element {
    let mut rng = rng();
    let mut question_sets: Vec<QuestionSet> = EMBEBBED
        .iter()
        .filter_map(|f| toml::from_str(f).ok())
        .collect();

    rsx! {
        {
            if let Ok(path) = std::env::current_exe() {
                let root_dir: PathBuf = if cfg!(debug_assertions) {
                    PathBuf::from("G:/マイドライブ/勉強/Questions")
                } else {
                    path.parent().unwrap_or(&path).to_path_buf()
                };

                match read_dir(root_dir) {
                    Ok(o) => {
                        let mut ok_files = o
                            .filter_map(|res| res.ok())
                            .map(|dir_entry| std::fs::read_to_string(dir_entry.path()))
                            .filter_map(|content| content.ok())
                            .map(|content| toml::from_str::<QuestionSet>(content.as_str()))
                            .filter_map(|question| question.ok())
                            .collect::<Vec<QuestionSet>>();
                        question_sets.append(&mut ok_files);
                        rsx! {}
                    }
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
        OptionButtons {
            options: question_sets
                .iter().map(|ok| ok.title.clone())
                .collect::<Vec<String>>(),
            on_click: move |index| {
                *selected.write() = question_sets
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
}
