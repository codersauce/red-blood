//! Records what red's terminals show and answer, from red's own files. `record-terminals` runs it.
//!
//! Except in `programs`, the program behind a terminal is a `RemoteProcess`, which red also has. So the recorder decides
//! which bytes arrive together, sees everything that would go to the program, and starts nothing.
#![allow(dead_code, unused_imports)] // red's files are complete, and this asks only a part of them

mod approvals;
mod cases;
mod color;
mod agent_tools {
    pub mod terminal;
}
mod embedded_terminal;
mod key_cases;
mod keyboard;
mod player;
mod programs;
mod random;
mod tab_stops;
mod theme;
mod unicode_utils;
mod windows;

/// red's own macro writes to a file. Here a message is part of the recording.
#[macro_export]
macro_rules! log {
    ($($arg:tt)*) => { $crate::player::note(format!($($arg)*)) };
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["screens"] => cases::all().iter().for_each(|case| println!("{}", player::play(case))),
        ["keys"] => key_cases::record(),
        ["sgr"] => embedded_terminal::recorder::sgr(),
        ["approvals"] => approvals::record(),
        ["spots"] => windows::spots(),
        ["names"] => windows::names(),
        ["programs"] => programs::record(),
        ["hold", kind] => programs::hold(kind),
        ["check", file] => player::check(file),
        _ => panic!("screens, keys, sgr, programs, approvals, spots, names or check FILE"),
    }
}
