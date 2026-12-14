             use std::collections::HashMap;

 pub const POLL_MS: u64 = 250;
 pub const RADIUS_M: f32 = 30.0;
 pub const GAP_MS: u64 = 2000;
 pub const MUTE_AFTER_MS: u64 = 4000;

 pub fn finish(h: u32) -> u32 {
    let h = h.wrapping_add(h << 3);
    let h = h ^ (h >> 11);
    h.wrapping_add(h << 15)
}

 pub fn unfinish(h: u32) -> u32 {
    let mut x = h;
    x = h.wrapping_sub(x << 15);
    x = h.wrapping_sub(x << 15);
    let mut y = x;
    for _ in 0..3 {
        y = x ^ (y >> 11);
    }
    y.wrapping_mul(0x38E3_8E39)
}

 pub fn joaat(name: &str) -> u32 {
    let mut h = 0u32;
    for b in name.bytes() {
        h = h.wrapping_add(u32::from(b.to_ascii_lowercase()));
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    finish(h)
}

             pub const REQUEST_CELLS: usize = 12;

 pub const PARAMS: u32 = 0xA7D9_38A5;

   pub fn request(context: u32, voice: u32, line: i32) -> [u64; REQUEST_CELLS] {
    let _ = voice;
    let mut s = [0u64; REQUEST_CELLS];
    s[2] = u64::from(context);
    s[3] = if line > 0 { u64::from(line as u32) } else { 0xFFFF_FFFF } | (u64::from(PARAMS) << 32);
    s[4] = 4 << 32;
    s[5] = 2;
    s[8] = 0x0001_0101_0000_0002;
    s
}

 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    pub subject: u32,
    pub voice: u32,
    pub context: u32,
}

#[derive(Debug, Default, Clone, Copy)]
struct Seen {
    playing: u32,
    last: u32,
         sent: u32,
    sent_ms: u64,
    looked_ms: u64,
}

  #[derive(Debug, Default)]
pub struct Watch {
    seen: HashMap<u32, Seen>,
    pub sent: u64,
    pub held: u64,
}

impl Watch {
              pub fn look(&mut self, now: u64, subject: u32, playing: u32, last: u32, voice: u32) -> Option<Line> {
        let first = !self.seen.contains_key(&subject);
        let s = self.seen.entry(subject).or_default();
        let before = *s;
        s.playing = playing;
        s.last = last;
        s.looked_ms = now;
        if first {
            s.sent = if playing != 0 { playing } else { last };
            return None;
        }
        let new = if playing != 0 && playing != before.playing {
            playing
        } else if last != 0 && last != before.last && last != before.playing {
            last
        } else {
            return None;
        };
        if new == s.sent && now.saturating_sub(s.sent_ms) < GAP_MS * 2 {
            return None;
        }
        if s.sent_ms != 0 && now.saturating_sub(s.sent_ms) < GAP_MS {
            self.held += 1;
            return None;
        }
        s.sent = new;
        s.sent_ms = now;
        self.sent += 1;
        Some(Line { subject, voice, context: new })
    }

         pub fn forget_older(&mut self, before: u64) {
        self.seen.retain(|_, s| s.looked_ms >= before);
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

  #[derive(Debug, Default)]
pub struct Say {
    said: HashMap<u32, (u32, u64)>,
    pub played: u64,
    pub dropped: u64,
}

impl Say {
         pub fn admit(&mut self, now: u64, subject: u32, context: u32) -> bool {
        if let Some(&(was, at)) = self.said.get(&subject)
            && (now.saturating_sub(at) < GAP_MS || (was == context && now.saturating_sub(at) < GAP_MS * 2))
        {
            self.dropped += 1;
            return false;
        }
        self.said.insert(subject, (context, now));
        self.played += 1;
        true
    }

              pub fn to_mute(&mut self, now: u64) -> Vec<u32> {
        let quiet: Vec<u32> = self.said.iter().filter(|(_, (_, at))| now.saturating_sub(*at) >= MUTE_AFTER_MS).map(|(&s, _)| s).collect();
        for s in &quiet {
            self.said.remove(s);
        }
        quiet
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joaat_matches_known_hashes() {
        assert_eq!(joaat("greet"), 0x3F3E_7468);
        assert_eq!(joaat("insult"), 0x0499_2367);
        assert_eq!(joaat("lo_police_officer"), 0xADBC_0C67);
        assert_eq!(joaat("GREET"), joaat("greet"), "lowercase");
    }

    #[test]
    fn unfinish_undoes_finish() {
        for x in [0u32, 1, 9, 0x1234_5678, 0xFFFF_FFFF, 0x8000_0000, 0xDEAD_BEEF] {
            assert_eq!(unfinish(finish(x)), x, "{x:#x}");
            assert_eq!(finish(unfinish(x)), x, "{x:#x}");
        }
        let mut x = 0x9E37_79B9u32;
        for _ in 0..10_000 {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            assert_eq!(unfinish(finish(x)), x);
        }
    }

    #[test]
    fn request_is_what_the_scripts_pass() {
        let s = request(0xD57D_D02E, 0, 0);
        assert_eq!(&s[1..9], &[0, 0xD57D_D02E, 0xA7D9_38A5_FFFF_FFFF, 0x4_0000_0000, 2, 0, 0, 0x0001_0101_0000_0002]);
        assert_eq!(request(1, 0, 3)[3] as u32, 3, "a fixed line");
    }

    #[test]
    fn a_new_line_is_told_once() {
        let mut w = Watch::default();
        assert_eq!(w.look(0, 7, 0xC1, 0, 0x55), None, "first look: not news");
        assert_eq!(w.look(250, 7, 0xC1, 0, 0x55), None, "the same line still playing");
        assert_eq!(w.look(500, 7, 0, 0xC1, 0x55), None, "it ended");
        let l = w.look(3000, 7, 0xC2, 0xC1, 0x55).expect("a new line");
        assert_eq!(l, Line { subject: 7, voice: 0x55, context: 0xC2 });
        assert_eq!(w.look(3250, 7, 0, 0xC2, 0x55), None, "its end is not another line");
    }

    #[test]
    fn a_line_too_short_to_be_seen_playing_is_told_by_the_last_played() {
        let mut w = Watch::default();
        w.look(0, 1, 0, 0xA, 0x55);
        assert_eq!(w.look(250, 1, 0, 0xB, 0x55).map(|l| l.context), Some(0xB));
    }

    #[test]
    fn no_ped_speaks_more_than_once_per_gap() {
        let mut w = Watch::default();
        w.look(0, 1, 0, 0, 0x55);
        assert!(w.look(250, 1, 0xA, 0, 0x55).is_some());
        assert_eq!(w.look(500, 1, 0xB, 0xA, 0x55), None, "too soon");
        assert_eq!(w.held, 1);
        assert!(w.look(250 + GAP_MS, 1, 0xC, 0xB, 0x55).is_some());
        w.look(0, 2, 0, 0, 0x66);
        assert!(w.look(300, 2, 0xA, 0, 0x66).is_some());
        w.forget_older(1000);
        assert_eq!(w.look(5000, 2, 0xD, 0, 0x66), None, "forgotten: first look again");
    }

    #[test]
    fn the_receiver_drops_repeats_and_mutes_quiet_copies() {
        let mut s = Say::default();
        assert!(s.admit(0, 4, 0xA));
        assert!(!s.admit(100, 4, 0xB), "within the gap");
        assert!(!s.admit(GAP_MS + 10, 4, 0xA), "the same line again soon");
        assert!(s.admit(GAP_MS + 10, 4, 0xC));
        assert!(s.admit(0, 5, 0xA), "another copy");
        assert_eq!(s.to_mute(MUTE_AFTER_MS), vec![5]);
        assert!(s.to_mute(MUTE_AFTER_MS + 1).is_empty(), "given once");
        assert_eq!((s.played, s.dropped), (3, 2));
    }
}
