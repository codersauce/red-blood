//! A stand-in for an agent's program: it only passes both pipes on, so that the recorder itself can play the program.
use std::{
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, Write},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::Duration,
};

use serde_json::Value;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

/// Far longer than anything takes. Only a mistake in a script gets here.
pub const PATIENCE: Duration = Duration::from_secs(20);

pub struct Wire {
    pub program: PathBuf,
    folder: PathBuf,
    to_red: Option<File>,
    from_red: UnboundedReceiver<Value>,
}

impl Wire {
    /// `version` is what the program prints for `--version`.
    pub fn new(folder: &Path, version: &str) -> anyhow::Result<Self> {
        fs::create_dir_all(folder)?;
        let place = |name: &str| folder.join(name);
        fs::write(place("status"), "0")?;
        fs::write(place("complaint"), "")?;
        let here = folder.display();
        let program = place("agent");
        // It opens `to_red` before red can see a sign of it. Otherwise `end` could close the pipe too early.
        fs::write(&program, format!(
            "#!/bin/sh\n[ \"$1\" = --version ] && {{ echo '{version}'; exit 0; }}\n\
             printf '%s\\0' \"$@\" > '{here}/arguments'\npwd > '{here}/cwd'\n\
             env | grep -E '^(RED_TEST_GIVEN|CLAUDE_CODE_ENTRYPOINT)=' > '{here}/environment'\n\
             exec 3<&0 4< '{here}/to_red'\ncat <&3 > '{here}/from_red' &\ncat <&4\n\
             cat '{here}/complaint' >&2\nexit \"$(cat '{here}/status')\"\n",
        ))?;
        fs::set_permissions(&program, fs::Permissions::from_mode(0o700))?;
        let (to_red, from_red) = Self::pipes(folder)?;
        Ok(Self { program, folder: folder.into(), to_red: Some(to_red), from_red })
    }

    /// Red can start the program again. Only after red has noticed the end of the one before.
    pub fn renew(&mut self) -> anyhow::Result<()> {
        for pipe in ["to_red", "from_red"] { fs::remove_file(self.folder.join(pipe))? }
        let (to_red, from_red) = Self::pipes(&self.folder)?;
        (self.to_red, self.from_red) = (Some(to_red), from_red);
        Ok(())
    }

    fn pipes(folder: &Path) -> anyhow::Result<(File, UnboundedReceiver<Value>)> {
        for pipe in ["to_red", "from_red"] {
            nix::unistd::mkfifo(&folder.join(pipe), nix::sys::stat::Mode::S_IRWXU)?;
        }
        // Open for both ways, so that opening doesn't wait for the program.
        let to_red = OpenOptions::new().read(true).write(true).open(folder.join("to_red"))?;
        let (sender, from_red) = unbounded_channel();
        let pipe = folder.join("from_red");
        std::thread::spawn(move || {
            let Ok(file) = File::open(pipe) else { return };
            for line in BufReader::new(file).lines() {
                let Ok(line) = line else { return };
                if sender.send(serde_json::from_str(&line).unwrap_or(Value::String(line))).is_err() { return }
            }
        });
        Ok((to_red, from_red))
    }

    pub fn send(&mut self, message: &Value) -> anyhow::Result<()> { self.send_text(&format!("{message}\n")) }

    pub fn send_text(&mut self, text: &str) -> anyhow::Result<()> {
        let pipe = self.to_red.as_mut().ok_or_else(|| anyhow::anyhow!("the program ended"))?;
        tokio::task::block_in_place(|| pipe.write_all(text.as_bytes()))?;
        Ok(())
    }

    /// The program ends, with this status and these words on stderr.
    pub fn end(&mut self, status: u8, complaint: &str) -> anyhow::Result<()> {
        fs::write(self.folder.join("status"), status.to_string())?;
        fs::write(self.folder.join("complaint"), complaint)?;
        self.to_red = None;
        Ok(())
    }

    /// What red wrote next. None once it closed the pipe.
    pub async fn frame(&mut self) -> anyhow::Result<Option<Value>> {
        tokio::time::timeout(PATIENCE, self.from_red.recv()).await.map_err(|_| anyhow::anyhow!("red wrote nothing"))
    }

    pub fn try_frame(&mut self) -> Option<Value> { self.from_red.try_recv().ok() }

    pub fn arguments(&self) -> anyhow::Result<Vec<String>> {
        let text = fs::read_to_string(self.folder.join("arguments"))?;
        Ok(text.split_terminator('\0').map(str::to_owned).collect())
    }

    /// Only the variables that red sets. The rest could hold secrets of whoever records.
    pub fn environment(&self) -> anyhow::Result<String> { Ok(fs::read_to_string(self.folder.join("environment"))?) }

    pub fn cwd(&self) -> anyhow::Result<String> { Ok(fs::read_to_string(self.folder.join("cwd"))?.trim_end().into()) }
}
