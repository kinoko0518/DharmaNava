const MAX_WIDTH:usize = 600;
const HEIGHT:usize = 32;

const HIGHLIGHT:&str = "#ccff00ff";
const NORMAL:&str = "#ecececff";

const ROUNDER:usize = 25;
const SHARPER:usize = 5;

const SPACING:usize = 10;

pub mod button;
pub use button::*;

pub mod quest;
pub use quest::*;

pub mod textfield;
pub use textfield::*;