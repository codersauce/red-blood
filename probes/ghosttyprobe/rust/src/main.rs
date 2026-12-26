//! The same steps as ../main.blood, with red's crate. run.sh compares what both print.
use ghostty_vt::{
    fmt::{Format, Formatter, FormatterOptions},
    key, mouse, paste,
    render::{CellIterator, RenderState, RowIterator},
    style::{RgbColor, Underline},
    terminal::{ColorScheme, Event, Options, Point, PointCoordinate, ScrollViewport, Terminal},
};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn color(color: Option<RgbColor>) -> String {
    color.map_or("-".into(), |RgbColor { r, g, b }| format!("{r},{g},{b}"))
}

struct Drawing(RenderState, RowIterator, CellIterator);

fn draw(terminal: &Terminal, Drawing(state, rows, cells): &mut Drawing) {
    let snapshot = state.update(terminal).unwrap();
    let mut rows = rows.update(&snapshot).unwrap();
    let mut y = 0;
    while let Some(row) = rows.next() {
        let mut cells = cells.update(row).unwrap();
        let mut x = 0;
        while let Some(cell) = cells.next() {
            let mut text = String::new();
            cell.graphemes_utf8(&mut text).unwrap();
            let style = cell.style().unwrap();
            let wide = cell.raw_cell().unwrap().wide().unwrap() as i32;
            assert_eq!(style.underline, Underline::None);
            let flags = u16::from(style.bold)
                | u16::from(style.italic) << 1
                | u16::from(style.faint) << 2
                | u16::from(style.inverse) << 4
                | u16::from(style.invisible) << 5;
            if !text.is_empty() || wide != 0 || flags != 0 {
                let (fg, bg) = (color(cell.fg_color().unwrap()), color(cell.bg_color().unwrap()));
                println!("cell {y} {x} {} wide={wide} flags={flags} fg={fg} bg={bg}", hex(text.as_bytes()));
            }
            x += 1;
        }
        y += 1;
    }
    let cursor = snapshot.cursor().unwrap();
    let at = cursor.viewport.map_or((0, 0, 0), |at| (1, at.x, at.y));
    println!("cursor {} {} {} {} {}", at.0, at.1, at.2, u8::from(cursor.visible), cursor.visual_style as i32);
    snapshot.clean().unwrap();
}

fn numbers(terminal: &Terminal) {
    let total = terminal.total_rows().unwrap();
    println!("at {} {} of {total}", terminal.cursor_x().unwrap(), terminal.cursor_y().unwrap());
    for y in 0..total {
        let at = Point::Screen(PointCoordinate { x: 0, y: y as u32 });
        let row = terminal.grid_ref(at).unwrap().row().unwrap();
        println!("row {y} wrapped={}", u8::from(row.is_wrap_continuation().unwrap()));
    }
}

fn press(terminal: &Terminal, encoder: &mut key::Encoder, code: key::Key, mods: key::Mods, text: &str, plain: char) -> String {
    let mut event = key::Event::new().unwrap();
    event.set_action(key::Action::Press).set_key(code).set_mods(mods).set_utf8(Some(text)).set_unshifted_codepoint(plain);
    let mut bytes = Vec::new();
    encoder.set_options_from_terminal(terminal);
    encoder.encode_to_vec(&event, &mut bytes).unwrap();
    hex(&bytes)
}

fn main() {
    let mut terminal = Terminal::new(Options { cols: 20, rows: 5, ..Options::default() }).unwrap();
    terminal.set_scrollback_max_bytes(None).unwrap().set_scrollback_max_lines(Some(100)).unwrap();
    terminal.set_xtversion(Some("red 0.18".into()));
    terminal.set_color_scheme(Some(ColorScheme::Dark));
    terminal.set_default_fg_color(Some(RgbColor { r: 208, g: 208, b: 208 })).unwrap();
    terminal.set_default_bg_color(Some(RgbColor { r: 0, g: 0, b: 0 })).unwrap();
    terminal.resize(20, 5, 1, 1).unwrap();
    let mut drawing = Drawing(RenderState::new().unwrap(), RowIterator::new().unwrap(), CellIterator::new().unwrap());

    terminal.vt_write("plain \x1b[1;31mred\x1b[0m \x1b[38;2;1;2;3;48;5;4mrgb\x1b[0m\r\n".as_bytes());
    terminal.vt_write("日本 👩‍👩‍👧 e\u{301} \x1b[7;2mdim\x1b[0m\r\n".as_bytes());
    terminal.vt_write(b"a line that is too long for twenty columns\r\n");
    terminal.vt_write(b"\x1b]2;My title\x07\x1b[6n\x1b[c\x1b[>c\x1b[>q\x1b[18t\x1b[?996n");
    terminal.vt_write(b"\x1b]52;c;aGVsbG8=\x07\x1b]9;4;1;42\x07\x1b[?2026h\x1b[?2026l\x1b[4 qend");
    for event in terminal.events() {
        match event {
            Event::PtyWrite(bytes) => println!("event 1 0 {}", hex(&bytes)),
            Event::TitleChanged(title) => println!("event 2 0 {}", hex(title.as_bytes())),
            Event::ClipboardWrite(write) => println!("event 3 {} {}", write.location as i32, hex(&write.contents[0].data)),
            Event::ProgressReport { state, progress } => {
                println!("event 4 {} ", state as i32 * 256 + progress.map_or(255, i32::from));
            }
            Event::RenderHold(held) => println!("event 5 {} ", i32::from(held)),
            _ => {}
        }
    }
    draw(&terminal, &mut drawing);
    numbers(&terminal);
    let options = FormatterOptions::new().with_format(Format::Vt).with_unwrap(true).with_trim(true);
    println!("transcript {}", hex(&Formatter::new(&terminal, options).unwrap().format_alloc().unwrap()));
    terminal.scroll_viewport(ScrollViewport::Delta(-2));
    draw(&terminal, &mut drawing);
    terminal.scroll_viewport(ScrollViewport::Bottom);
    terminal.resize(30, 4, 1, 1).unwrap();
    draw(&terminal, &mut drawing);
    numbers(&terminal);

    let mut encoder = key::Encoder::new().unwrap();
    println!("key ctrl-c {}", press(&terminal, &mut encoder, key::Key::C, key::Mods::CTRL, "c", 'c'));
    println!("key up {}", press(&terminal, &mut encoder, key::Key::ArrowUp, key::Mods::empty(), "", '\0'));
    terminal.vt_write(b"\x1b[?1h\x1b[>1u");
    println!("key up {}", press(&terminal, &mut encoder, key::Key::ArrowUp, key::Mods::empty(), "", '\0'));
    println!("key ctrl-c {}", press(&terminal, &mut encoder, key::Key::C, key::Mods::CTRL, "c", 'c'));

    terminal.vt_write(b"\x1b[?1000h\x1b[?1006h");
    let mut encoder = mouse::Encoder::new().unwrap();
    let mut event = mouse::Event::new().unwrap();
    encoder.set_options_from_terminal(&terminal).set_size(mouse::EncoderSize {
        screen_width: 20,
        screen_height: 5,
        cell_width: 1,
        cell_height: 1,
        padding_top: 0,
        padding_bottom: 0,
        padding_right: 0,
        padding_left: 0,
    });
    event.set_action(mouse::Action::Press).set_button(Some(mouse::Button::Left)).set_position(mouse::Position { x: 7.5, y: 2.5 });
    let mut bytes = Vec::new();
    encoder.encode_to_vec(&event, &mut bytes).unwrap();
    println!("mouse {}", hex(&bytes));

    let mut out = [0; 64];
    let length = paste::encode(&mut b"a\nb\x1b[201~c".to_vec(), true, &mut out).unwrap();
    println!("paste {}", hex(&out[..length]));
    let outside = terminal.grid_ref(Point::Active(PointCoordinate { x: 0, y: 99 }));
    assert_eq!(outside.unwrap_err(), ghostty_vt::error::Error::InvalidValue);
    println!("outside -2\nnull -2");
}
