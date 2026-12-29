"""Adds a line per step to Rust red's recorder, in a copy: text, cursor, mode, whether the history is sound."""
import sys
p=sys.argv[1]+'/src/editor/recorder.rs'; t=open(p).read()
a="    fn record_step(&mut self, result: Option<String>) {\n"; assert t.count(a)==1
t=t.replace(a,a+"        self.print_look();\n")
b="    fn record_start(&mut self) {\n"; assert t.count(b)==1
t=t.replace(b,'''    fn print_look(&self) {
        use std::io::Write;
        let Some(path) = std::env::var_os("LOOK_OUT") else { return };
        let test = std::thread::current().name().unwrap_or("main").to_string();
        let windows = self.window_manager.windows();
        let window = &windows[self.window_manager.active_window_id()];
        let Some(buffer) = self.buffer_manager.iter().nth(window.buffer_index) else { return };
        let history = &buffer.undo_history;
        let sound = history.validate().err().map_or("sound".to_string(), |error| error.to_string());
        let line = json!({"name": test, "text": buffer.contents(), "at": [window.cy + window.vtop, window.cx],
            "mode": self.mode, "open": history.is_transaction_active(), "sound": sound, "history": history});
        let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        writeln!(file, "{line}").unwrap();
    }

'''+b); open(p,'w').write(t)
