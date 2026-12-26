//! What tmux.rs uses of red, for tools/recorder/record-tmux.
#![allow(dead_code)]
mod color {
    #[derive(Clone, Debug)]
    pub enum Color {
        Rgb { r: u8, g: u8, b: u8 },
    }
}
mod tmux;

use std::ops::Range;

#[derive(Clone, Debug, Default)]
pub struct Style {
    pub fg: Option<color::Color>,
    pub bg: Option<color::Color>,
}
pub struct StyleInfo;
pub struct Theme;

impl Theme {
    fn get_style(&self, _scope: &str) -> Option<Style> {
        None
    }
}

fn push_style(_style: Option<&Style>, _range: Range<usize>, _spans: &mut Vec<StyleInfo>) {}

fn main() {
    tmux::record::print();
}
