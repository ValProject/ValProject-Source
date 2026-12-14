       use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

  pub fn path(role: &str, env: Option<&str>, exe: Option<&Path>) -> Option<PathBuf> {
    match env.map(str::trim) {
        Some(off) if ["off", "0", "no", "false"].contains(&off.to_ascii_lowercase().as_str()) => None,
        Some(file) if !file.is_empty() => Some(PathBuf::from(file)),
        _ => {
            let logs = exe?.parent()?.parent()?.join("logs");
            logs.is_dir().then(|| logs.join(format!("coop-{role}.jsonl")))
        }
    }
}

 pub fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn unix_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

#[derive(Debug, Default)]
pub struct Recorder {
    file: Option<BufWriter<File>>,
    pub path: Option<PathBuf>,
    pub lines: u64,
}

impl Recorder {
              pub fn open(role: &str) -> Self {
        let env = std::env::var("JAXE_COOP_STATS").ok();
        let exe = std::env::current_exe().ok();
        let Some(path) = path(role, env.as_deref(), exe.as_deref()) else { return Self::default() };
        Self::at(path)
    }

    pub fn at(path: PathBuf) -> Self {
        let file = if crate::entry::resumed() {
            std::fs::OpenOptions::new().append(true).create(true).open(&path)
        } else {
            if path.is_file() {
                let _ = std::fs::rename(&path, path.with_extension("prev.jsonl"));
            }
            File::create(&path)
        };
        match file {
            Ok(file) => Self { file: Some(BufWriter::new(file)), path: Some(path), lines: 0 },
            Err(_) => Self::default(),
        }
    }

              pub fn line(&mut self, kind: &str, members: &str) {
        let Some(file) = self.file.as_mut() else { return };
        let comma = if members.is_empty() { "" } else { "," };
        let ok = writeln!(file, "{{\"unix_ms\":{},\"kind\":{}{comma}{members}}}", unix_ms(), quote(kind)).is_ok() && file.flush().is_ok();
        if ok {
            self.lines += 1;
        } else {
            self.file = None;
        }
    }

         pub fn event(&mut self, what: &str, detail: &str) {
        self.line("event", &format!("\"what\":{},\"detail\":{}", quote(what), quote(detail)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_goes_where_asked_or_beside_the_program_or_nowhere() {
        assert_eq!(path("host", Some("off"), None), None);
        assert_eq!(path("host", Some("C:/x/y.jsonl"), None), Some(PathBuf::from("C:/x/y.jsonl")));
        assert_eq!(path("host", None, None), None);
        let root = std::env::temp_dir().join(format!("jaxe-coop-stats-{}", std::process::id()));
        std::fs::create_dir_all(root.join("bin")).expect("folder");
        let exe = root.join("bin").join("jaxe.exe");
        assert_eq!(path("guest", None, Some(&exe)), None);
        std::fs::create_dir_all(root.join("logs")).expect("folder");
        assert_eq!(path("guest", Some(" "), Some(&exe)), Some(root.join("logs").join("coop-guest.jsonl")));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn lines_are_json_and_the_run_before_is_kept() {
        let root = std::env::temp_dir().join(format!("jaxe-coop-stats-lines-{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("folder");
        let file = root.join("coop-host.jsonl");
        let mut first = Recorder::at(file.clone());
        first.event("connected", "to \"Kite\"\n");
        first.line("second", "\"a\":1");
        assert_eq!(first.lines, 2);
        drop(first);
        let text = std::fs::read_to_string(&file).expect("file");
        let lines: Vec<&str> = text.lines().collect();
        assert!(lines[0].starts_with("{\"unix_ms\":") && lines[0].ends_with(",\"kind\":\"event\",\"what\":\"connected\",\"detail\":\"to \\\"Kite\\\"\\n\"}"), "{}", lines[0]);
        assert!(lines[1].ends_with(",\"kind\":\"second\",\"a\":1}"));
        let mut second = Recorder::at(file.clone());
        second.line("start", "");
        drop(second);
        assert_eq!(std::fs::read_to_string(root.join("coop-host.prev.jsonl")).expect("kept"), text);
        assert!(std::fs::read_to_string(&file).expect("file").trim_end().ends_with(",\"kind\":\"start\"}"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
