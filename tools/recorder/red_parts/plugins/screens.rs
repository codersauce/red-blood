//! What changed on the screen from step to step.
use serde_json::{json, Value};

use super::printed;
use crate::{theme::Style, ui::render_buffer::RenderBuffer};

#[derive(Default)]
pub struct Screens {
    shown: Option<RenderBuffer>,
    /// All styles so far. A row names them by their place in here.
    styles: Vec<Style>,
}

impl Screens {
    /// The rows that changed: number, text, and runs of cells with the same style.
    /// A cell with more or less than one character stands between two `\u{1}`.
    pub fn changed(&mut self, buffer: RenderBuffer) -> Value {
        let rows = (0..buffer.height).filter_map(|y| self.row(&buffer, y)).collect();
        self.shown = Some(buffer);
        rows
    }

    pub fn styles(&self) -> Value {
        self.styles.iter().map(|style| printed::to_json(&format!("{style:?}"))).collect()
    }

    fn row(&mut self, buffer: &RenderBuffer, y: usize) -> Option<Value> {
        let part = y * buffer.width..(y + 1) * buffer.width;
        let cells = &buffer.cells[part.clone()];
        if self.shown.as_ref().is_some_and(|shown| shown.cells[part] == *cells) {
            return None;
        }
        let text: String = cells.iter().map(|cell| if cell.text.chars().count() == 1 { cell.text.clone() } else { format!("\u{1}{}\u{1}", cell.text) }).collect();
        let mut runs: Vec<[usize; 2]> = Vec::new();
        for cell in cells {
            let place = self.styles.iter().position(|style| *style == cell.style).unwrap_or_else(|| {
                self.styles.push(cell.style.clone());
                self.styles.len() - 1
            });
            match runs.last_mut() {
                Some([count, last]) if *last == place => *count += 1,
                _ => runs.push([1, place]),
            }
        }
        Some(json!([y, text, runs]))
    }
}
