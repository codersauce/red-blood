use crate::{quote, Random};
use json_comments::StripComments;
use std::io::Read;

const PIECES: &[&str] = &[
    "{", "}", "[1, 2]", "\"text\"", "\"a // b\"", "\"/* c */\"", "\"\\\"\"", "\"\\\\\"", "\"", "\\", ":", ",", " ", "\n",
    "\r\n", "// line\n", "// no end", "# hash\n", "#", "/* block */", "/* two\nlines */", "/*", "*/", "/", "//", "/**/",
    "/***/", "*", "é", "世", "true", "1.5e3",
];

/// `null` stands for an error, such as a comment or a text without an end.
pub fn record() {
    let mut random = Random(3);
    for piece in PIECES {
        strip(piece);
    }
    for _ in 0..1500 {
        let count = 1 + random.below(9);
        strip(&random.text(PIECES, count));
    }
}

fn strip(text: &str) {
    let mut stripped = String::new();
    let answer = match StripComments::new(text.as_bytes()).read_to_string(&mut stripped) {
        Ok(_) => quote(&stripped),
        Err(_) => "null".into(),
    };
    println!(r#"{{"text":{},"stripped":{answer}}}"#, quote(text));
}
