//! Asks minisign-verify about signatures of red's releases, whole and damaged, the way red's src/update.rs does.

use crate::{quote, Random};
use minisign_verify::{PublicKey, Signature};

const RELEASES: &str = "pkg/minisign/fixtures/releases";
const PARTS: [&str; 3] = ["key", "signature", "message"];

/// Each line replaces the bytes `start` to `end` of one of the three texts, and has what comes out.
pub fn record() {
    let mut random = Random(5);
    for release in ["v0.17.0", "v0.16.3", "v0.15.1"] {
        let read = |name: String| std::fs::read_to_string(format!("{RELEASES}/{name}")).unwrap();
        let key = read("release-signing.pub".into()).lines().nth(1).unwrap().to_string();
        let texts = [key, read(format!("{release}.minisig")), read(format!("{release}.txt"))];
        let show = |part: usize, start: usize, end: usize, text: &str| {
            let mut texts = texts.clone();
            texts[part].replace_range(start..end, text);
            println!(
                r#"{{"release":{},"part":{},"start":{start},"end":{end},"text":{},"result":{}}}"#,
                quote(release), quote(PARTS[part]), quote(text), quote(&check(&texts)),
            );
        };
        show(0, 0, 0, "");
        for part in 0..3 {
            let length = texts[part].len();
            show(part, 0, length, "");
            show(part, length, length, "\n");
            show(part, length - 1, length, "");
            for text in ["\r\n", "=", " ", "é", "\0"] {
                show(part, length, length, text);
                show(part, 0, 0, text);
            }
            for _ in 0..150 {
                let start = random.below(length);
                let letter = b"ABCxyz019+/= \n"[random.below(14)] as char;
                let end = (start + [0, 1, 1, 1, 2, 9][random.below(6)]).min(length);
                show(part, start, end, &if random.below(5) == 0 { String::new() } else { letter.to_string() });
            }
        }
        // Whole lines of the signature missing, doubled, or ending in another way.
        let lines: Vec<&str> = texts[1].split_inclusive('\n').collect();
        let mut start = 0;
        for line in &lines {
            show(1, start, start + line.len(), "");
            show(1, start, start, line);
            show(1, start + line.len() - 1, start + line.len(), "\r\n");
            start += line.len();
        }
        // The last character of a group can have bits that don't count.
        for last in ["B", "C", "Q", "g", "w", "="] {
            let end = texts[0].len();
            show(0, end - 1, end, last);
        }
        // The two letters that name the algorithm: old, unknown, and prehashed in the key.
        for start in ["RWR", "RXR", "RUR", "AAA"] {
            show(0, 0, 3, start);
            let at = lines[0].len();
            show(1, at, at + 3, start);
        }
    }
}

fn check([key, signature, message]: &[String; 3]) -> String {
    let key = match PublicKey::from_base64(key) {
        Ok(key) => key,
        Err(error) => return format!("key: {error}"),
    };
    let signature = match Signature::decode(signature) {
        Ok(signature) => signature,
        Err(error) => return format!("signature: {error}"),
    };
    match key.verify(message.as_bytes(), &signature, false) {
        Ok(()) => format!("signed: {}", signature.trusted_comment()),
        Err(error) => error.to_string(),
    }
}
