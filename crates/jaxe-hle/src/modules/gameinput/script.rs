                              use std::fmt;
use std::time::{Duration, Instant};

use super::{
    A, B, DOWN, LEFT, LEFT_SHOULDER, LEFT_STICK, MENU, PadState, RIGHT, RIGHT_SHOULDER,
    RIGHT_STICK, Source, UP, VIEW, X, Y,
};

const BUTTONS: [(&str, u32); 14] = [
    ("A", A),
    ("B", B),
    ("X", X),
    ("Y", Y),
    ("MENU", MENU),
    ("VIEW", VIEW),
    ("UP", UP),
    ("DOWN", DOWN),
    ("LEFT", LEFT),
    ("RIGHT", RIGHT),
    ("LEFT_SHOULDER", LEFT_SHOULDER),
    ("RIGHT_SHOULDER", RIGHT_SHOULDER),
    ("LEFT_STICK", LEFT_STICK),
    ("RIGHT_STICK", RIGHT_STICK),
];

const PRESS: Duration = Duration::from_millis(150);

#[derive(Clone, Copy, Debug, PartialEq)]
enum When {
    Seconds(Duration),
    Frame(u64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum What {
         Enter,
    Press(u32, Duration),
    Down(u32),
    Up(u32),
         Stick(usize, f32, f32),
    Trigger(usize, f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Step {
    when: When,
    what: What,
}

fn button_name(bit: u32) -> &'static str {
    BUTTONS.iter().find(|b| b.1 == bit).map_or("?", |b| b.0)
}

fn side_name(side: usize) -> &'static str {
    if side == 0 { "l" } else { "r" }
}

impl fmt::Display for What {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            What::Enter => write!(f, "key enter"),
            What::Press(b, held) => write!(f, "press {} {} ms", button_name(b), held.as_millis()),
            What::Down(b) => write!(f, "down {}", button_name(b)),
            What::Up(b) => write!(f, "up {}", button_name(b)),
            What::Stick(s, x, y) => write!(f, "stick {} {x} {y}", side_name(s)),
            What::Trigger(s, v) => write!(f, "trigger {} {v}", side_name(s)),
        }
    }
}

fn when(word: &str) -> Result<When, String> {
    if let Some(frame) = word.strip_prefix('f') {
        frame
            .parse()
            .map(When::Frame)
            .map_err(|_| format!("bad frame `{word}`"))
    } else if let Some(seconds) = word.strip_suffix('s') {
        seconds
            .parse::<f64>()
            .ok()
            .filter(|s| *s >= 0.0)
            .and_then(|s| Duration::try_from_secs_f64(s).ok())
            .map(When::Seconds)
            .ok_or_else(|| format!("bad time `{word}`"))
    } else {
        Err(format!("`{word}` is no time (`<seconds>s` or `f<frame>`)"))
    }
}

fn button(word: &str) -> Result<u32, String> {
    BUTTONS
        .iter()
        .find(|b| b.0.eq_ignore_ascii_case(word))
        .map(|b| b.1)
        .ok_or_else(|| format!("unknown button `{word}`"))
}

fn side(word: &str) -> Result<usize, String> {
    match word {
        "l" | "L" => Ok(0),
        "r" | "R" => Ok(1),
        _ => Err(format!("`{word}` is neither l nor r")),
    }
}

fn level(word: &str, low: f32) -> Result<f32, String> {
    word.parse::<f32>()
        .ok()
        .filter(|v| (low..=1.0).contains(v))
        .ok_or_else(|| format!("`{word}` is not a number from {low} to 1"))
}

fn what(words: &[&str]) -> Result<What, String> {
    Ok(match words {
        ["key", "enter" | "ENTER"] => What::Enter,
        ["press", b] => What::Press(button(b)?, PRESS),
        ["press", b, ms] => {
            let ms = ms
                .parse::<u64>()
                .ok()
                .filter(|&ms| ms > 0)
                .ok_or_else(|| format!("`{ms}` is no hold in milliseconds"))?;
            What::Press(button(b)?, Duration::from_millis(ms))
        }
        ["down", b] => What::Down(button(b)?),
        ["up", b] => What::Up(button(b)?),
        ["stick", s, x, y] => What::Stick(side(s)?, level(x, -1.0)?, level(y, -1.0)?),
        ["trigger", s, v] => What::Trigger(side(s)?, level(v, 0.0)?),
        _ => return Err("not a step (press, down, up, stick, trigger)".into()),
    })
}

 fn parse(text: &str) -> Result<Vec<Step>, (usize, String)> {
    let mut steps = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or_default();
        let words: Vec<&str> = line.split_whitespace().collect();
        let Some((first, rest)) = words.split_first() else {
            continue;
        };
        let step = when(first).and_then(|when| what(rest).map(|what| Step { when, what }));
        steps.push(step.map_err(|e| (i + 1, e))?);
    }
    Ok(steps)
}

 struct Scripted {
    host: Box<dyn Source>,
    started: Instant,
         pending: Vec<Step>,
    buttons: u32,
         releases: Vec<(Instant, u32)>,
    enter_until: Option<Instant>,
    sticks: [Option<(f32, f32)>; 2],
    triggers: [Option<f32>; 2],
    live: Option<Live>,
}

  struct Live {
    path: std::path::PathBuf,
    taken: usize,
    looked: Option<Instant>,
}

const LIVE_EVERY: Duration = Duration::from_millis(50);

impl Live {
         fn new_steps(&mut self, now: Instant) -> Vec<What> {
        if self.looked.is_some_and(|at| now.saturating_duration_since(at) < LIVE_EVERY) {
            return Vec::new();
        }
        self.looked = Some(now);
        let Ok(text) = std::fs::read_to_string(&self.path) else {
            return Vec::new();
        };
        let whole = text.rfind('\n').map_or("", |end| &text[..=end]);
        let lines: Vec<&str> = whole.lines().collect();
        let mut out = Vec::new();
        for line in lines.iter().skip(self.taken) {
            let line = line.split('#').next().unwrap_or_default();
            let words: Vec<&str> = line.split_whitespace().collect();
            if words.is_empty() {
                continue;
            }
            match what(&words) {
                Ok(step) => out.push(step),
                Err(e) => tracing::warn!("input live: `{}` skipped: {e}", line.trim()),
            }
        }
        self.taken = self.taken.max(lines.len());
        out
    }
}

impl Scripted {
    fn apply(&mut self, what: What, now: Instant) {
        match what {
            What::Enter => self.enter_until = Some(now + PRESS),
            What::Press(bit, held) => {
                self.buttons |= bit;
                self.releases.push((now + held, bit));
            }
            What::Down(bit) => self.buttons |= bit,
            What::Up(bit) => self.buttons &= !bit,
            What::Stick(s, x, y) => self.sticks[s] = (x != 0.0 || y != 0.0).then_some((x, y)),
            What::Trigger(s, v) => self.triggers[s] = (v != 0.0).then_some(v),
        }
    }

              fn advance(&mut self) {
        let now = Instant::now();
        if self.enter_until.is_some_and(|until| now >= until) { self.enter_until = None; }
        let buttons = &mut self.buttons;
        self.releases.retain(|&(at, bit)| {
            let due = at <= now;
            if due {
                *buttons &= !bit;
            }
            !due
        });
        if let Some(live) = self.live.as_mut() {
            for what in live.new_steps(now) {
                tracing::info!("input live: {what}");
                self.apply(what, now);
            }
        }
        if self.pending.is_empty() {
            return;
        }
        let elapsed = now.saturating_duration_since(self.started);
        let frame = jaxe_gpu::frame::current();
        let due = |s: &Step| match s.when {
            When::Seconds(at) => elapsed >= at,
            When::Frame(at) => frame >= at,
        };
        let (due, left): (Vec<Step>, Vec<Step>) =
            std::mem::take(&mut self.pending).into_iter().partition(due);
        self.pending = left;
        for step in due {
            tracing::debug!(
                "input script: frame {frame}, {:.1} s: {}",
                elapsed.as_secs_f64(),
                step.what
            );
            self.apply(step.what, now);
        }
    }

         fn over(&self, pad: PadState) -> PadState {
        let [(left_x, left_y), (right_x, right_y)] = [
            self.sticks[0].unwrap_or((pad.left_x, pad.left_y)),
            self.sticks[1].unwrap_or((pad.right_x, pad.right_y)),
        ];
        PadState {
            buttons: pad.buttons | self.buttons,
            left_trigger: self.triggers[0].unwrap_or(pad.left_trigger),
            right_trigger: self.triggers[1].unwrap_or(pad.right_trigger),
            left_x,
            left_y,
            right_x,
            right_y,
        }
    }
}

impl Source for Scripted {
    fn pad(&mut self, slot: usize) -> Option<PadState> {
        let host = self.host.pad(slot);
        if slot != 0 {
            return host;
        }
        self.advance();
        Some(self.over(host.unwrap_or_default()))
    }
    fn keys(&mut self) -> Vec<super::KeyState> {
        self.advance();
        let mut keys = self.host.keys();
        if self.enter_until.is_some() && !keys.iter().any(|key|key.virtual_key == 0x0d) {
            keys.push(super::KeyState { scan_code:0x1c, code_point:13, virtual_key:0x0d, dead_key:false });
        }
        keys
    }
    fn rumbler(&self) -> super::Rumbler {
        self.host.rumbler()
    }
}

 fn process_start() -> Instant {
    use std::time::{SystemTime, UNIX_EPOCH};
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    let zero = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
    let ok = unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &mut created,
            &mut exited,
            &mut kernel,
            &mut user,
        )
    };
    let now = Instant::now();
    let created = (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime);
    let created = Duration::from_nanos(created.saturating_mul(100));
    let since_1601 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        + Duration::from_secs(11_644_473_600);
    let start = since_1601
        .checked_sub(created)
        .filter(|_| ok != 0 && created != Duration::ZERO)
        .and_then(|age| now.checked_sub(age));
    match start {
        Some(start) => start,
        None => {
            tracing::warn!("input script: no process start time; seconds count from now");
            now
        }
    }
}

    pub(super) fn wrap(host: Box<dyn Source>) -> Box<dyn Source> {
    let live = std::env::var_os("JAXE_INPUT_LIVE").filter(|p| !p.is_empty()).map(|path| {
        let path = std::path::PathBuf::from(path);
        tracing::info!(path = %path.display(), "input live: lines added to this file are played on pad slot 0, which is connected from now on");
        Live { path, taken: 0, looked: None }
    });
    let steps = std::env::var_os("JAXE_INPUT_SCRIPT").filter(|p| !p.is_empty()).and_then(|path| {
        let path = std::path::PathBuf::from(path);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) => {
                tracing::warn!(path = %path.display(), %e, "input script: not read, none is played");
                return None;
            }
        };
        match parse(&text) {
            Ok(steps) => {
                tracing::info!(
                    path = %path.display(),
                    steps = steps.len(),
                    "input script: played on pad slot 0, which is connected from now on"
                );
                Some(steps)
            }
            Err((line, e)) => {
                tracing::warn!(path = %path.display(), line, "input script: refused, none is played: {e}");
                None
            }
        }
    });
    if steps.is_none() && live.is_none() {
        return host;
    }
    let started = process_start();
    if steps.is_some() {
        tracing::info!(process_age_s = format_args!("{:.1}", started.elapsed().as_secs_f64()), "input script: seconds count from the process start");
    }
    Box::new(Scripted {
        host,
        started,
        pending: steps.unwrap_or_default(),
        buttons: 0,
        releases: Vec::new(),
        enter_until: None,
        sticks: [None; 2],
        triggers: [None; 2],
        live,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn benchmark_enter_is_scoped_and_released() {
        struct Empty;
        impl Source for Empty {
            fn pad(&mut self, _:usize)->Option<PadState>{None}
            fn keys(&mut self)->Vec<super::super::KeyState>{Vec::new()}
            fn rumbler(&self)->super::super::Rumbler{Box::new(|_,_,_|{})}
        }
        assert_eq!(what(&["key","enter"]).unwrap(),What::Enter);
        assert!(what(&["key","unknown"]).is_err());
        let mut source=Scripted {host:Box::new(Empty),started:Instant::now(),pending:Vec::new(),buttons:0,releases:Vec::new(),enter_until:None,sticks:[None;2],triggers:[None;2],live:None};
        source.apply(What::Enter,Instant::now());
        assert_eq!(source.keys().iter().filter(|key|key.virtual_key==0x0d).count(),1);
        source.enter_until=Some(Instant::now()-Duration::from_secs(1));
        assert!(source.keys().is_empty());
    }

    #[test]
    fn live_takes_whole_new_lines_once() {
        let path = std::env::temp_dir().join(format!("jaxe-input-live-{}.txt", std::process::id()));
        std::fs::write(&path, "press A\nstick r 0.5 0\nbogus line\nstick r 0").unwrap();
        let mut live = Live { path: path.clone(), taken: 0, looked: None };
        let t = Instant::now();
        assert_eq!(live.new_steps(t), vec![What::Press(A, PRESS), What::Stick(1, 0.5, 0.0)]);
        std::fs::write(&path, "press A\nstick r 0.5 0\nbogus line\nstick r 0 0\n").unwrap();
        assert_eq!(live.new_steps(t + Duration::from_millis(10)), vec![]);
        assert_eq!(live.new_steps(t + LIVE_EVERY), vec![What::Stick(1, 0.0, 0.0)]);
        assert_eq!(live.new_steps(t + LIVE_EVERY * 2), vec![]);
        let _ = std::fs::remove_file(&path);
    }
}
