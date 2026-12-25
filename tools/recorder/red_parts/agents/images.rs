//! The pictures of a message to an agent, and what red's `agent_images` answers about texts that name them.
//!
//! `image_files.json` holds the small files that these recordings and those of the providers talk about, `[name, content]`,
//! where the content is base64, `"folder"` or `"missing"`. They lie in `WORK/pictures`.
//! Each line of `image_texts.jsonl` is one conversation: steps `{"do", "answer", "files"}`, where `files` are the pictures
//! that red knows afterwards. `image_paths.jsonl` asks about single paths and pastes.
use std::path::{Path, PathBuf};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde_json::{json, Value};

use super::super::Random;
use crate::agent_images::{is_image_name, markdown, pasted_image_file, AttachedImages};

/// Pictures that red can send, then some that it can't.
pub const NAMES: [&str; 6] = ["small.png", "photo.JPG", "a café shot.png", "missing.png", "words.png", "folder.png"];

pub fn path(work: &Path, name: &str) -> PathBuf { work.join("pictures").join(name) }

/// Up to three pictures for a prompt. The same one can come twice.
pub fn some(work: &Path, random: &mut Random) -> Vec<PathBuf> { (0..random.below(4)).map(|_| path(work, NAMES[random.below(NAMES.len())])).collect() }

pub fn write(work: &Path) -> anyhow::Result<()> {
    std::fs::create_dir_all(path(work, "folder.png"))?;
    let picture = image::RgbImage::from_fn(6, 4, |x, y| image::Rgb([x as u8 * 40, y as u8 * 60, 128]));
    picture.save_with_format(path(work, "small.png"), image::ImageFormat::Png)?;
    picture.save_with_format(path(work, "photo.JPG"), image::ImageFormat::Jpeg)?;
    image::RgbImage::new(1, 1).save_with_format(path(work, "a café shot.png"), image::ImageFormat::Png)?;
    Ok(std::fs::write(path(work, "words.png"), "only words\n")?)
}

pub fn files(work: &Path) -> Value {
    let content = |name: &str| {
        let path = path(work, name);
        if path.is_dir() { json!("folder") } else { std::fs::read(path).map_or(json!("missing"), |bytes| json!(STANDARD.encode(bytes))) }
    };
    json!(NAMES.map(|name| json!([name, content(name)])))
}

const PIECES: [&str; 24] = [
    "[Image #1]", "[Image #1]", "[Image #2]", "[Image #2]", "[Image #3]", "[Image #4]", "[Image #7]", "[Image #12]", "[Image #0]", "[Image #007]", "[Image #+1]", "[Image #]",
    "[Image #150]", "[Image #99999999999999999999]", "[Image #1", "[image #1]", "[", "]", " ", "look ", "é", "世", "\n", "1]",
];

fn text(random: &mut Random) -> String { (0..random.below(7)).map(|_| PIECES[random.below(PIECES.len())]).collect() }

/// A place between two characters.
fn place(random: &mut Random, text: &str) -> usize {
    let mut at = random.below(text.len() + 1);
    while !text.is_char_boundary(at) { at -= 1 }
    at
}

fn file(random: &mut Random) -> PathBuf { format!("/p/{}.png", ["a", "b", "c", "d é", "e"][random.below(5)]).into() }

pub fn texts() -> Vec<Value> { (0..400).map(|number| conversation(Random(31_000 + number))).collect() }

fn conversation(mut random: Random) -> Value {
    let random = &mut random;
    let mut images = AttachedImages::default();
    let mut steps = vec![];
    for _ in 0..4 + random.below(16) {
        let (act, answer) = match random.below(12) {
            0..=2 => {
                let file = file(random);
                (json!(["attach", file]), json!(images.attach(file)))
            }
            3 | 4 => {
                let text = text(random);
                let found: Vec<_> = images.in_text(&text).iter().map(|image| json!([image.number, image.file])).collect();
                (json!(["in_text", text]), json!(found))
            }
            5 | 6 => {
                let text = text(random);
                let (one, other) = (place(random, &text), place(random, &text));
                let range = one.min(other)..one.max(other);
                (json!(["reference_at", text, range]), json!(images.reference_at(&text, &range)))
            }
            7 | 8 => {
                let before = text(random);
                let (one, other) = (place(random, &before), place(random, &before));
                let mut after = before.clone();
                after.replace_range(one.min(other)..one.max(other), "");
                // An edit that does more than delete.
                if random.below(8) == 0 { after.push_str("new") }
                (json!(["leftovers", before, after]), json!(images.leftovers(&before, &after)))
            }
            9 | 10 => {
                let text = text(random);
                let files: Vec<_> = (0..random.below(4)).map(|_| file(random)).collect();
                (json!(["adopt", text, files]), json!(images.adopt(&text, &files)))
            }
            _ => {
                let text = text(random);
                images.settle(&text);
                (json!(["settle", text]), Value::Null)
            }
        };
        steps.push(json!({"do": act, "answer": answer, "files": images}));
    }
    json!(steps)
}

pub fn paths(work: &Path) -> anyhow::Result<Vec<Value>> {
    let mut rows = vec![];
    for name in [
        "/a/b.png", "/a/b.PNG", "/a/b.jpeg", "/a/b.Jpg", "/a/b.gif", "/a/b.webp", "/a/b", "/a/.png", "/a/b.png/", "/", "", "b.png", "/a b/é 世.png", "/a/[x]_*~`<&!.png", "/a/50%.png", "/a/<x>\\y.png",
        "/a/line\nbreak\u{7}\u{85}.png", "/a/\u{1b}[31m.png",
    ] {
        let path = Path::new(name);
        rows.push(json!({"path": name, "image": is_image_name(path), "markdown": markdown(path)}));
    }
    // A name that starts with ~ would look into the user's home folder.
    let shot = path(work, "a café shot.png").display().to_string();
    let small = path(work, "small.png").display().to_string();
    let escaped = shot.replace(' ', "\\ ");
    let link = format!("file://{}", shot.replace(' ', "%20").replace('é', "%C3%A9"));
    let mut pastes = vec![
        shot.clone(), small.clone(), format!("'{shot}'"), format!("\"{shot}\""), format!("'{shot}"), format!("\"{shot}'"), escaped.clone(), format!("  {escaped} \n"), format!("'{escaped}'"), link.clone(),
        format!("file://{shot}"), format!("'{link}'"), format!("file://localhost{small}"), "file://".into(), format!("{small}\n{small}"), format!("{small} {small}"), format!("{small}\\"), format!("look {small}"),
        "pictures/small.png".into(), String::new(), " ".into(), "'".into(), "''".into(), "\\".into(),
    ];
    pastes.extend(["photo.JPG", "missing.png", "words.png", "folder.png"].map(|name| path(work, name).display().to_string()));
    for paste in pastes { rows.push(json!({"paste": paste, "file": pasted_image_file(&paste)})) }
    rows.iter().map(|row| Ok(serde_json::from_str(&row.to_string().replace(work.to_str().unwrap(), "WORK"))?)).collect()
}
