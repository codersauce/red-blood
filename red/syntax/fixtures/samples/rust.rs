//! Crate docs with `code`.
#![allow(dead_code)]
use std::{collections::HashMap, fmt::{self, Display}};

/// Doc comment for Point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point<T = f64> {
    pub x: T,
    y: T, // trailing
}

const LIMIT: usize = 1_000;
static NAME: &str = "red \u{1F600} \"quoted\" \\ end";

impl<T: Display + Copy> Point<T> {
    pub fn new(x: T, y: T) -> Self {
        Self { x, y }
    }

    async fn show<'a>(&'a self, label: &'a str) -> Result<String, fmt::Error> {
        let text = format!("{label}: {} / {}", self.x, self.y);
        if text.is_empty() {
            return Err(fmt::Error);
        }
        Ok(text)
    }
}

/* block /* nested */ comment */
macro_rules! square {
    ($e:expr) => { $e * $e };
}

pub enum Shape { Circle(f64), Square { side: u32 }, Empty }

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(r) if *r > 0.0 => 3.14 * square!(r),
        Shape::Square { side } => (*side as f64).powi(2),
        _ => 0f64,
    }
}

fn main() {
    let mut map: HashMap<char, Vec<i64>> = HashMap::new();
    for (index, ch) in "héllo 世界\n".chars().enumerate() {
        map.entry(ch).or_default().push(index as i64);
    }
    let raw = r#"raw "text" {}"#;
    let add = |a: i32, b: i32| -> i32 { a + b };
    'outer: loop {
        while add(1, 0x2f) != 0b11 { break 'outer; }
    }
    println!("{} {raw} {:?}", area(&Shape::Circle(2.5)), b'x');
}
