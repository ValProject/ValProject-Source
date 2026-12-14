                        use crate::reliable::Incoming;

pub const LEN: usize = 32;

pub const K_SHOT: u8 = 1;
pub const K_DAMAGE: u8 = 2;
pub const K_RAGDOLL: u8 = 3;
pub const K_ENTER: u8 = 4;
pub const K_EXIT: u8 = 5;
pub const K_SPEECH: u8 = 6;

 pub const SPEECH_MAX_AGE_MS: u32 = 1500;

 pub const SHOT_MAX_AGE_MS: u32 = 500;
 pub const STATE_MAX_AGE_MS: u32 = 5000;
 pub const RAGDOLL_START_MAX_AGE_MS: u32 = 1500;
 pub const VEHICLE_MAX_AGE_MS: u32 = 3000;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum What {
              Shot { weapon: u32, target: [f32; 3] },
              Damage { health: u16, armour: u16, weapon: u32 },
              Ragdoll { start: bool, min_ms: u16, max_ms: u16, push: [f32; 3] },
              Enter { vehicle: u32, seat: i8, warp: bool },
         Exit { seat: i8, warp: bool },
              Speech { voice: u32, context: u32, line: u32 },
}

impl What {
    pub fn kind(&self) -> u8 {
        match self {
            What::Shot { .. } => K_SHOT,
            What::Damage { .. } => K_DAMAGE,
            What::Ragdoll { .. } => K_RAGDOLL,
            What::Enter { .. } => K_ENTER,
            What::Exit { .. } => K_EXIT,
            What::Speech { .. } => K_SPEECH,
        }
    }

         pub fn max_age_ms(&self) -> u32 {
        match self {
            What::Shot { .. } => SHOT_MAX_AGE_MS,
            What::Speech { .. } => SPEECH_MAX_AGE_MS,
            What::Ragdoll { start: true, .. } => RAGDOLL_START_MAX_AGE_MS,
            What::Enter { .. } | What::Exit { .. } => VEHICLE_MAX_AGE_MS,
            What::Damage { .. } | What::Ragdoll { start: false, .. } => STATE_MAX_AGE_MS,
        }
    }

                   pub fn apply_late(&self) -> bool {
        !matches!(self, What::Shot { .. } | What::Ragdoll { start: true, .. } | What::Speech { .. })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Event {
         pub id: u16,
         pub t_ms: u32,
         pub subject: u32,
    pub what: What,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    Length,
    Kind(u8),
         Value,
}

fn put_f32s(out: &mut [u8], v: [f32; 3]) {
    for (i, x) in v.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&x.to_le_bytes());
    }
}

fn get_f32s(b: &[u8]) -> [f32; 3] {
    std::array::from_fn(|i| f32::from_le_bytes([b[i * 4], b[i * 4 + 1], b[i * 4 + 2], b[i * 4 + 3]]))
}

fn finite(v: [f32; 3]) -> bool {
    v.iter().all(|x| x.is_finite() && x.abs() < 1.0e6)
}

impl Event {
    pub fn encode(&self) -> [u8; LEN] {
        let mut b = [0u8; LEN];
        b[0..2].copy_from_slice(&self.id.to_le_bytes());
        b[2] = self.what.kind();
        b[4..8].copy_from_slice(&self.t_ms.to_le_bytes());
        b[8..12].copy_from_slice(&self.subject.to_le_bytes());
        let p = &mut b[12..];
        match self.what {
            What::Shot { weapon, target } => {
                p[0..4].copy_from_slice(&weapon.to_le_bytes());
                put_f32s(&mut p[4..16], target);
            }
            What::Damage { health, armour, weapon } => {
                p[0..2].copy_from_slice(&health.to_le_bytes());
                p[2..4].copy_from_slice(&armour.to_le_bytes());
                p[4..8].copy_from_slice(&weapon.to_le_bytes());
            }
            What::Ragdoll { start, min_ms, max_ms, push } => {
                b[3] = u8::from(start);
                let p = &mut b[12..];
                p[0..2].copy_from_slice(&min_ms.to_le_bytes());
                p[2..4].copy_from_slice(&max_ms.to_le_bytes());
                put_f32s(&mut p[4..16], push);
            }
            What::Enter { vehicle, seat, warp } => {
                b[3] = u8::from(warp);
                let p = &mut b[12..];
                p[0..4].copy_from_slice(&vehicle.to_le_bytes());
                p[4] = seat as u8;
            }
            What::Exit { seat, warp } => {
                b[3] = u8::from(warp);
                b[12] = seat as u8;
            }
            What::Speech { voice, context, line } => {
                let p = &mut b[12..];
                p[0..4].copy_from_slice(&voice.to_le_bytes());
                p[4..8].copy_from_slice(&context.to_le_bytes());
                p[8..12].copy_from_slice(&line.to_le_bytes());
            }
        }
        b
    }

    pub fn decode(b: &[u8]) -> Result<Event, DecodeError> {
        if b.len() != LEN {
            return Err(DecodeError::Length);
        }
        let id = u16::from_le_bytes([b[0], b[1]]);
        if id == 0 {
            return Err(DecodeError::Value);
        }
        let flags = b[3];
        let t_ms = u32::from_le_bytes([b[4], b[5], b[6], b[7]]);
        let subject = u32::from_le_bytes([b[8], b[9], b[10], b[11]]);
        let p = &b[12..];
        let u16_at = |i: usize| u16::from_le_bytes([p[i], p[i + 1]]);
        let u32_at = |i: usize| u32::from_le_bytes([p[i], p[i + 1], p[i + 2], p[i + 3]]);
        let seat_ok = |s: i8| (-1..=15).contains(&s);
        let what = match b[2] {
            K_SHOT => {
                let target = get_f32s(&p[4..16]);
                if !finite(target) {
                    return Err(DecodeError::Value);
                }
                What::Shot { weapon: u32_at(0), target }
            }
            K_DAMAGE => What::Damage { health: u16_at(0), armour: u16_at(2), weapon: u32_at(4) },
            K_RAGDOLL => {
                let push = get_f32s(&p[4..16]);
                if flags > 1 || !finite(push) {
                    return Err(DecodeError::Value);
                }
                What::Ragdoll { start: flags == 1, min_ms: u16_at(0), max_ms: u16_at(2), push }
            }
            K_ENTER => {
                let seat = p[4] as i8;
                if flags > 1 || !seat_ok(seat) {
                    return Err(DecodeError::Value);
                }
                What::Enter { vehicle: u32_at(0), seat, warp: flags == 1 }
            }
            K_EXIT => {
                let seat = p[0] as i8;
                if flags > 1 || !seat_ok(seat) {
                    return Err(DecodeError::Value);
                }
                What::Exit { seat, warp: flags == 1 }
            }
            K_SPEECH => {
                if flags != 0 || u32_at(4) == 0 {
                    return Err(DecodeError::Value);
                }
                What::Speech { voice: u32_at(0), context: u32_at(4), line: u32_at(8) }
            }
            k => return Err(DecodeError::Kind(k)),
        };
        Ok(Event { id, t_ms, subject, what })
    }
}

 #[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verdict {
         Repeat,
         Stale,
         Play(Event),
         Apply(Event),
}

 #[derive(Debug, Default)]
pub struct Gate {
    incoming: Incoming,
    pub played: u64,
    pub applied: u64,
    pub stale: u64,
    pub repeats: u64,
}

impl Gate {
              pub fn admit(&mut self, event: Event, age_ms: u32) -> Verdict {
        if !self.incoming.take(event.id) {
            self.repeats += 1;
            return Verdict::Repeat;
        }
        if age_ms <= event.what.max_age_ms() {
            self.played += 1;
            Verdict::Play(event)
        } else if event.what.apply_late() {
            self.applied += 1;
            Verdict::Apply(event)
        } else {
            self.stale += 1;
            Verdict::Stale
        }
    }

         pub fn acks(&mut self) -> Vec<u16> {
        self.incoming.acks()
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

  pub fn age_ms(sender_now_ms: u32, event_t_ms: u32) -> u32 {
    let d = sender_now_ms.wrapping_sub(event_t_ms) as i32;
    d.max(0) as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reliable::Outgoing;

    fn all() -> Vec<What> {
        vec![
            What::Shot { weapon: 0x1234_5678, target: [10.5, -20.25, 3.0] },
            What::Damage { health: 150, armour: 20, weapon: 0xDEAD_BEEF },
            What::Ragdoll { start: true, min_ms: 1500, max_ms: 3000, push: [1.0, 2.0, 3.0] },
            What::Ragdoll { start: false, min_ms: 0, max_ms: 0, push: [0.0; 3] },
            What::Enter { vehicle: 77, seat: 0, warp: false },
            What::Enter { vehicle: 0, seat: -1, warp: true },
            What::Exit { seat: 2, warp: false },
            What::Exit { seat: -1, warp: true },
            What::Speech { voice: 0x1122_3344, context: 0x3F3E_7468, line: 0 },
            What::Speech { voice: 0, context: 1, line: 7 },
        ]
    }

    #[test]
    fn every_kind_round_trips() {
        for (i, what) in all().into_iter().enumerate() {
            let e = Event { id: i as u16 + 1, t_ms: 4_000_000_000, subject: 9, what };
            let b = e.encode();
            assert_eq!(b.len(), LEN);
            assert_eq!(Event::decode(&b), Ok(e), "{what:?}");
        }
    }

    #[test]
    fn bad_bodies_are_refused() {
        let e = Event { id: 5, t_ms: 1, subject: 0, what: What::Shot { weapon: 1, target: [0.0; 3] } };
        let good = e.encode();
        assert_eq!(Event::decode(&good[..LEN - 1]), Err(DecodeError::Length));
        let mut b = good;
        b[0] = 0;
        b[1] = 0;
        assert_eq!(Event::decode(&b), Err(DecodeError::Value), "number 0");
        let mut b = good;
        b[2] = 99;
        assert_eq!(Event::decode(&b), Err(DecodeError::Kind(99)));
        let mut b = good;
        b[16..20].copy_from_slice(&f32::NAN.to_le_bytes());
        assert_eq!(Event::decode(&b), Err(DecodeError::Value), "target not a number");
        let enter = Event { id: 5, t_ms: 1, subject: 0, what: What::Enter { vehicle: 1, seat: 0, warp: false } }.encode();
        let mut b = enter;
        b[16] = 40;
        assert_eq!(Event::decode(&b), Err(DecodeError::Value), "no such seat");
        let mut b = enter;
        b[3] = 7;
        assert_eq!(Event::decode(&b), Err(DecodeError::Value), "flags");
        let speech = Event { id: 5, t_ms: 1, subject: 3, what: What::Speech { voice: 1, context: 2, line: 0 } }.encode();
        let mut b = speech;
        b[16..20].fill(0);
        assert_eq!(Event::decode(&b), Err(DecodeError::Value), "no context");
    }

    #[test]
    fn a_late_line_is_not_said() {
        let mut gate = Gate::default();
        let line = |id| Event { id, t_ms: 0, subject: 4, what: What::Speech { voice: 1, context: 2, line: 0 } };
        assert_eq!(gate.admit(line(1), SPEECH_MAX_AGE_MS), Verdict::Play(line(1)));
        assert_eq!(gate.admit(line(2), SPEECH_MAX_AGE_MS + 1), Verdict::Stale);
    }

    #[test]
    fn age_wraps() {
        assert_eq!(age_ms(1000, 400), 600);
        assert_eq!(age_ms(100, u32::MAX - 99), 200, "across the wrap");
        assert_eq!(age_ms(400, 1000), 0, "from the future");
    }

    #[test]
    fn late_ones_are_played_applied_or_dropped() {
        let mut gate = Gate::default();
        let ev = |id, what| Event { id, t_ms: 0, subject: 0, what };
        let shot = ev(1, What::Shot { weapon: 1, target: [0.0; 3] });
        assert_eq!(gate.admit(shot, 100), Verdict::Play(shot));
        assert_eq!(gate.admit(shot, 100), Verdict::Repeat, "heard before");
        let late_shot = ev(2, What::Shot { weapon: 1, target: [0.0; 3] });
        assert_eq!(gate.admit(late_shot, SHOT_MAX_AGE_MS + 1), Verdict::Stale);
        let hit = ev(3, What::Damage { health: 10, armour: 0, weapon: 0 });
        assert_eq!(gate.admit(hit, 4000), Verdict::Play(hit));
        let old_hit = ev(4, What::Damage { health: 10, armour: 0, weapon: 0 });
        assert_eq!(gate.admit(old_hit, 60_000), Verdict::Apply(old_hit), "health stays right");
        let fall = ev(5, What::Ragdoll { start: true, min_ms: 1000, max_ms: 1000, push: [0.0; 3] });
        assert_eq!(gate.admit(fall, 2000), Verdict::Stale, "its time is over");
        let up = ev(6, What::Ragdoll { start: false, min_ms: 0, max_ms: 0, push: [0.0; 3] });
        assert_eq!(gate.admit(up, 9000), Verdict::Apply(up));
        let out = ev(7, What::Exit { seat: -1, warp: false });
        assert_eq!(gate.admit(out, 3500), Verdict::Apply(out));
        let mut acks = gate.acks();
        acks.sort_unstable();
        assert_eq!(acks, vec![1, 2, 3, 4, 5, 6, 7]);
        assert_eq!((gate.played, gate.applied, gate.stale, gate.repeats), (2, 3, 2, 1));
    }

    #[test]
    fn sent_until_heard_over_a_lossy_link() {
        let mut out: Outgoing<Event> = Outgoing::default();
        let mut gate = Gate::default();
        let mut shown = Vec::new();
        for i in 0..10u32 {
            let e = out.push(1000 + u64::from(i), 0, |id| Event { id, t_ms: 0, subject: 0, what: What::Enter { vehicle: i, seat: 0, warp: false } });
            if i % 2 == 0 {
                if let Verdict::Play(e) = gate.admit(e, 10) {
                    shown.push(e);
                }
            }
        }
        for round in 1..=2u64 {
            for (_, e) in out.due(round * 200, Some(20)) {
                if let Verdict::Play(e) = gate.admit(e, 10) {
                    shown.push(e);
                }
            }
            out.ack(&gate.acks());
        }
        assert_eq!(out.waiting(), 0, "all acknowledged");
        assert_eq!(shown.len(), 10, "each shown exactly once");
        let mut ids: Vec<u16> = shown.iter().map(|e| e.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 10);
    }
}
