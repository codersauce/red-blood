//! A file to look at.
use std::fmt;

fn main() {
    let name = "世界";
    println!("Hello {name}"); // a comment that goes on and on, further than any preview is wide, so it has to be cut or wrapped
}

struct Point {
    x: u32,
	y: u32,
}

impl Point {
    fn sum(&self) -> u32 {
        self.x + self.y
    }
}
// 19
// 20
// 21
// 22
// 23
// 24
// 25
// 26
// 27
// 28
// 29
// 30
// 31
// 32
// 33
// 34
