use crate::components::*;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

#[derive(Serialize, Deserialize)]
struct AppSetting {
    question_dir: String,
}

fn get_setting_ideal() -> Option<PathBuf> {
    const SETTING_FILE: &str = "setting.toml";
    let current = std::env::current_exe().ok()?;
    Some(current.join(SETTING_FILE))
}

fn write_setting(setting: &AppSetting) -> Result<(), ()> {
    match (toml::to_string(&setting), get_setting_ideal()) {
        (Ok(s), Some(path)) => {
            let mut file = File::create(path).or(Err(()))?;
            write!(file, "{}", s).map(|_| ()).map_err(|_| ())
        }
        _ => Err(()),
    }
}

#[component]
pub fn Setting() -> Element {
    let question_dir = use_signal(|| String::new());

    rsx! {
        h3 {"問題のフォルダ"}
        TextFieldSingleLine {
            content: question_dir
        }
        Button {
            content: "設定を保存".to_string(),
            on_click: move |_| {
                let app_setting = AppSetting {
                    question_dir: question_dir.read().to_string()
                };
                if let Err(_) = write_setting(&app_setting) {
                    println!("Failed to write setting into toml.");
                }
            },
            highlight: false
        }
    }
}
