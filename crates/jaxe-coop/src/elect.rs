       pub const ELECT_FRAMES: i64 = 60;
pub const LOST_FRAMES: i64 = 90;

#[derive(Debug, Default)]
pub struct Election {
    chosen: Option<i64>,
    chosen_seen: i64,
    start: Option<i64>,
         seen: Vec<(i64, i64, i64)>,
         pub elections: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
         No,
         Yes,
              Chosen { frames: i64, candidates: usize },
}

impl Election {
    pub fn chosen(&self) -> Option<i64> {
        self.chosen
    }

         pub fn call(&mut self, frame: i64, thread: i64) -> Verdict {
        if let Some(chosen) = self.chosen {
            if thread == chosen {
                self.chosen_seen = frame;
                return Verdict::Yes;
            }
            if frame - self.chosen_seen < LOST_FRAMES {
                return Verdict::No;
            }
            self.chosen = None;
            self.start = None;
        }
        let start = *self.start.get_or_insert_with(|| {
            self.seen.clear();
            frame
        });
        match self.seen.iter_mut().find(|s| s.0 == thread) {
            Some(s) if s.2 != frame => {
                s.1 += 1;
                s.2 = frame;
            }
            Some(_) => {}
            None => self.seen.push((thread, 1, frame)),
        }
        if frame - start < ELECT_FRAMES {
            return Verdict::No;
        }
        let Some(&(best, frames, _)) = self.seen.iter().max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0))) else {
            return Verdict::No;
        };
        self.chosen = Some(best);
        self.chosen_seen = frame;
        self.elections += 1;
        if best == thread { Verdict::Chosen { frames, candidates: self.seen.len() } } else { Verdict::No }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_thread_that_calls_on_most_frames_is_chosen() {
        let mut e = Election::default();
        let mut chosen_at = None;
        for frame in 0..200 {
            for thread in [5, 5, 9, 3] {
                if (thread == 9 && frame % 2 == 1) || (thread == 3 && frame < 30) {
                    continue;
                }
                match e.call(frame, thread) {
                    Verdict::Chosen { frames, candidates } => {
                        assert_eq!((thread, candidates), (5, 3));
                        assert_eq!(frames, 61);
                        chosen_at = Some(frame);
                    }
                    Verdict::Yes => assert_eq!(thread, 5),
                    Verdict::No => {}
                }
            }
        }
        assert_eq!(chosen_at, Some(60));
        assert_eq!(e.chosen(), Some(5));
        assert_eq!(e.elections, 1);
    }

    #[test]
    fn a_thread_that_stops_is_replaced() {
        let mut e = Election::default();
        for frame in 0..100 {
            e.call(frame, 5);
            e.call(frame, 9);
        }
        assert_eq!(e.chosen(), Some(5));
        let mut ticks = Vec::new();
        for frame in 100..400 {
            if e.call(frame, 9) != Verdict::No {
                ticks.push(frame);
            }
        }
        assert_eq!(e.chosen(), Some(9));
        assert_eq!(e.elections, 2);
        assert_eq!(ticks.first(), Some(&(99 + LOST_FRAMES + ELECT_FRAMES)));
        assert_eq!(*ticks.last().unwrap(), 399);
    }

    #[test]
    fn equal_callers_resolve_to_the_lowest_id() {
        let mut e = Election::default();
        for frame in 0..=ELECT_FRAMES {
            if frame != 0 {
                e.call(frame, 12);
            }
            e.call(frame, 4);
        }
        assert_eq!(e.chosen(), Some(4));
    }
}
