use serde::*;
use std::path::*;

#[derive(Serialize, Deserialize)]
struct AppSetting {
    question_set_directory: Vec<PathBuf>,
}

