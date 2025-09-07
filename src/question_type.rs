use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct OptionalQuestion {
    pub question: String,
    pub options: Vec<String>,
    pub correct: Vec<usize>,
    pub select_all: bool,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct TermQuestion {
    pub question: String,
    pub answer: Vec<String>,
    pub answer_all: bool,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct DescriptiveQuestion {
    pub question: String,
    pub model_answer: String,
    pub eval_point: String,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub enum Question {
    Optional(OptionalQuestion),
    Term(TermQuestion),
    Descriptive(DescriptiveQuestion)
}

#[derive(Serialize, Deserialize, Clone)]
pub struct QuestionSet {
    pub title: String,
    pub subject: String,
    pub author: String,
    pub questions: Vec<Question>,
}