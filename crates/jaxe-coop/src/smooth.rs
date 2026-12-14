     use crate::proto::PlayerState;

 pub const DELAY_MS: f64 = 80.0;
 pub const EXTRAPOLATE_MS: f64 = 250.0;
const KEEP: usize = 32;
  const OFFSET_CREEP_MS: f64 = 0.05;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
         Between,
         Ahead,
         Held,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub heading: f32,
         pub tilt: [f32; 2],
         pub latest: PlayerState,
    pub mode: Mode,
         pub age_ms: u64,
}

#[derive(Debug, Clone, Default)]
pub struct Buffer {
         snaps: Vec<(i64, PlayerState, [f32; 2])>,
         offset: Option<f64>,
    last_arrival_ms: u64,
         delay_ms: Option<f64>,
              predict: bool,
                   reckon: Option<crate::reckon::Policy>,
              blend: Option<([f32; 3], f32, u64)>,
}

  pub const BLEND_MS: u64 = 250;
 pub const BLEND_MAX_M: f32 = 4.0;

 const PREDICT_ACCEL_MAX: f32 = 12.0;

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

 fn lerp_angle(a: f32, b: f32, t: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let diff = (b - a + PI).rem_euclid(TAU) - PI;
    a + diff * t
}

impl Buffer {
         pub fn with_delay(delay_ms: f64) -> Self {
        Self { delay_ms: Some(delay_ms), ..Self::default() }
    }

         pub fn predicting() -> Self {
        Self { delay_ms: Some(0.0), predict: true, ..Self::default() }
    }

         pub fn reckoning(policy: crate::reckon::Policy) -> Self {
        Self { delay_ms: Some(0.0), reckon: Some(policy), ..Self::default() }
    }

    pub fn clear(&mut self) {
        *self = Self { delay_ms: self.delay_ms, predict: self.predict, reckon: self.reckon, ..Self::default() };
    }

         fn accel(&self) -> [f32; 3] {
        let n = self.snaps.len();
        if n < 2 {
            return [0.0; 3];
        }
        let (t0, a, _) = self.snaps[n - 2];
        let (t1, b, _) = self.snaps[n - 1];
        let dt = (t1 - t0) as f32 / 1000.0;
        if !(0.01..=0.3).contains(&dt) {
            return [0.0; 3];
        }
        let acc: [f32; 3] = std::array::from_fn(|i| (b.vel[i] - a.vel[i]) / dt);
        let size = acc.iter().map(|v| v * v).sum::<f32>().sqrt();
        if size > PREDICT_ACCEL_MAX { acc.map(|v| v * PREDICT_ACCEL_MAX / size) } else { acc }
    }

    pub fn len(&self) -> usize {
        self.snaps.len()
    }

    pub fn is_empty(&self) -> bool {
        self.snaps.is_empty()
    }

         pub fn push(&mut self, now_ms: u64, state: PlayerState) {
        self.push_tilted(now_ms, state, [0.0; 2]);
    }

              pub fn sender_now(&self, now_ms: u64) -> Option<u32> {
        Some((now_ms as f64 - self.offset?).round() as i64 as u32)
    }

         pub fn push_tilted(&mut self, now_ms: u64, state: PlayerState, tilt: [f32; 2]) {
        let t = match self.snaps.last() {
            Some(&(last_t, last, _)) => last_t + i64::from(state.t_ms.wrapping_sub(last.t_ms) as i32),
            None => i64::from(state.t_ms),
        };
        if self.snaps.last().is_some_and(|&(last_t, ..)| t <= last_t) {
            return;  
        }
        let sample = now_ms as f64 - t as f64;
        self.offset = Some(match self.offset {
            Some(offset) => (offset + OFFSET_CREEP_MS).min(sample),
            None => sample,
        });
        let before = self.reckon.and_then(|_| self.sample(now_ms)).filter(|s| s.mode != Mode::Held);
        self.last_arrival_ms = now_ms;
        self.snaps.push((t, state, tilt));
        if self.snaps.len() > KEEP {
            self.snaps.remove(0);
        }
        self.blend = None;
        if let (Some(before), Some(after)) = (before, self.sample(now_ms)) {
            let err: [f32; 3] = std::array::from_fn(|i| before.pos[i] - after.pos[i]);
            let size = err.iter().map(|v| v * v).sum::<f32>().sqrt();
            let turn = (before.heading - after.heading + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            if size <= BLEND_MAX_M && err.iter().all(|v| v.is_finite()) && turn.is_finite() {
                self.blend = Some((err, turn, now_ms));
            }
        }
    }

         pub fn newest(&self) -> Option<&PlayerState> {
        self.snaps.last().map(|(_, s, _)| s)
    }

         pub fn sample(&self, now_ms: u64) -> Option<Sample> {
        let &(newest_t, newest, newest_tilt) = self.snaps.last()?;
        let at = now_ms as f64 - self.offset? - self.delay_ms.unwrap_or(DELAY_MS);
        let age_ms = now_ms.saturating_sub(self.last_arrival_ms);
        let whole = |state: &PlayerState, tilt: [f32; 2], mode| Sample {
            pos: state.pos,
            vel: state.vel,
            heading: state.heading,
            tilt,
            latest: newest,
            mode,
            age_ms,
        };
        if let (Some(policy), true) = (self.reckon, at >= newest_t as f64) {
            use crate::reckon::Kin;
            let kin = |t: i64, s: &PlayerState| Kin { t_ms: t as u32, pos: s.pos, vel: s.vel, heading: s.heading, mode: s.move_state };
            let n = self.snaps.len();
            let last = kin(newest_t, &newest);
            let prev = (n >= 2).then(|| kin(self.snaps[n - 2].0, &self.snaps[n - 2].1));
            let ahead = at - newest_t as f64;
            let held = ahead > f64::from(policy.horizon_ms);
            let guess = crate::reckon::predict(&policy, prev.as_ref(), &last, at as i64 as u32);
            let mut out = whole(&newest, newest_tilt, if held { Mode::Held } else { Mode::Ahead });
            (out.pos, out.vel, out.heading) = (guess.pos, if held { [0.0; 3] } else { guess.vel }, guess.heading);
            if let Some((err, turn, since)) = self.blend {
                let left = 1.0 - now_ms.saturating_sub(since) as f32 / BLEND_MS as f32;
                if left > 0.0 {
                    for i in 0..3 {
                        out.pos[i] += err[i] * left;
                    }
                    out.heading += turn * left;
                }
            }
            return Some(out);
        }
        if at >= newest_t as f64 {
            let ahead = at - newest_t as f64;
            let run = (ahead.min(EXTRAPOLATE_MS) / 1000.0) as f32;
            let mut out = whole(&newest, newest_tilt, if ahead <= EXTRAPOLATE_MS { Mode::Ahead } else { Mode::Held });
            if self.predict {
                let acc = self.accel();
                let speed = newest.vel.iter().map(|v| v * v).sum::<f32>().sqrt();
                let along = if speed > 0.01 { (0..3).map(|i| acc[i] * newest.vel[i]).sum::<f32>() / speed } else { 0.0 };
                let t = if along < 0.0 && speed + along * run < 0.0 { speed / -along } else { run };
                for i in 0..3 {
                    out.pos[i] += newest.vel[i] * t + 0.5 * acc[i] * t * t;
                    out.vel[i] = newest.vel[i] + acc[i] * t;
                }
                if t < run {
                    out.vel = [0.0; 3];
                }
            } else {
                for i in 0..3 {
                    out.pos[i] += newest.vel[i] * run;
                }
            }
            if out.mode == Mode::Held {
                out.vel = [0.0; 3];
            }
            return Some(out);
        }
        let after = self.snaps.iter().position(|&(t, ..)| t as f64 > at).unwrap_or(self.snaps.len() - 1);
        if after == 0 {
            return Some(whole(&self.snaps[0].1, self.snaps[0].2, Mode::Between));
        }
        let (t0, a, a_tilt) = self.snaps[after - 1];
        let (t1, b, b_tilt) = self.snaps[after];
        let f = ((at - t0 as f64) / (t1 - t0) as f64).clamp(0.0, 1.0) as f32;
        let mut out = whole(&a, a_tilt, Mode::Between);
        for i in 0..3 {
            out.pos[i] = lerp(a.pos[i], b.pos[i], f);
            out.vel[i] = lerp(a.vel[i], b.vel[i], f);
        }
        out.heading = lerp_angle(a.heading, b.heading, f);
        out.tilt = [lerp_angle(a_tilt[0], b_tilt[0], f), lerp_angle(a_tilt[1], b_tilt[1], f)];
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_reckoned_correction_is_eased_in() {
        let mut b = Buffer::reckoning(crate::reckon::Policy::of(crate::reckon::Kind::Car));
        let st = |t: u32, x: f32, h: f32| PlayerState { t_ms: t, pos: [x, 0.0, 0.0], vel: [0.0; 3], heading: h, ..Default::default() };
        b.push(1000, st(0, 0.0, 0.0));
        b.push(1100, st(100, 2.0, 0.4));
        let s = b.sample(1100).unwrap();
        assert!(s.pos[0].abs() < 1e-3 && s.heading.abs() < 1e-3, "{s:?}");
        let s = b.sample(1100 + BLEND_MS / 2).unwrap();
        assert!((s.pos[0] - 1.0).abs() < 0.05 && (s.heading - 0.45).abs() < 0.02, "{s:?}");
        let s = b.sample(1100 + BLEND_MS).unwrap();
        assert!((s.pos[0] - 2.0).abs() < 1e-3 && (s.heading - 0.9).abs() < 1e-3, "{s:?}");
        b.push(1500, st(500, 20.0, 0.4));
        assert!((b.sample(1500).unwrap().pos[0] - 20.0).abs() < 1e-3);
    }

    use super::*;

    fn state(t_ms: u32, x: f32) -> PlayerState {
        PlayerState { t_ms, pos: [x, 0.0, 0.0], vel: [10.0, 0.0, 0.0], ..Default::default() }
    }

    #[test]
    fn a_tilt_is_blended_with_the_place() {
        let mut buffer = Buffer::with_delay(100.0);
        buffer.push_tilted(0, state(0, 0.0), [0.0, 0.2]);
        buffer.push_tilted(50, state(50, 0.5), [0.1, 0.4]);
        let s = buffer.sample(125).unwrap();
        assert_eq!(s.mode, Mode::Between);
        assert!((s.pos[0] - 0.25).abs() < 1e-4 && (s.tilt[0] - 0.05).abs() < 1e-4 && (s.tilt[1] - 0.3).abs() < 1e-4, "{s:?}");
    }

         fn fed(lag: u64, until_ms: u32) -> Buffer {
        let mut buffer = Buffer::with_delay(100.0);
        for t in (0..=until_ms).step_by(50) {
            buffer.push(u64::from(t) + lag, state(t, t as f32 / 100.0));
        }
        buffer
    }

    #[test]
    fn empty_gives_nothing() {
        assert!(Buffer::default().sample(10).is_none());
    }

    #[test]
    fn between_two_updates_is_on_the_line() {
        let buffer = fed(30, 1000);
        let s = buffer.sample(1055).unwrap();
        assert_eq!(s.mode, Mode::Between);
        assert!((s.pos[0] - 9.25).abs() < 1e-3, "{}", s.pos[0]);
        assert_eq!(s.latest.t_ms, 1000);
    }

    #[test]
    fn past_the_newest_runs_on_then_stands() {
        let buffer = fed(0, 1000);
        let s = buffer.sample(1200).unwrap();  
        assert_eq!(s.mode, Mode::Ahead);
        assert!((s.pos[0] - 11.0).abs() < 1e-3);
        let s = buffer.sample(3000).unwrap();
        assert_eq!(s.mode, Mode::Held);
        assert!((s.pos[0] - 12.5).abs() < 1e-3);
        assert_eq!(s.vel, [0.0; 3]);
        assert_eq!(s.age_ms, 2000);
    }

    #[test]
    fn late_and_uneven_delivery_keeps_the_motion_even() {
        let mut buffer = Buffer::default();
        for (i, t) in (0..=2000u32).step_by(50).enumerate() {
            let jitter = [0u64, 40, 10, 25, 5][i % 5];
            buffer.push(u64::from(t) + 20 + jitter, state(t, t as f32 / 100.0));
        }
        let mut last = f32::MIN;
        for now in (700..2000).step_by(16) {
            let s = buffer.sample(now).unwrap();
            assert!(s.pos[0] > last, "the copy went backwards at {now}");
            assert!(last == f32::MIN || (s.pos[0] - last - 0.16).abs() < 0.02, "uneven step at {now}");
            last = s.pos[0];
        }
    }

    #[test]
    fn an_update_out_of_order_is_dropped() {
        let mut buffer = fed(0, 500);
        buffer.push(600, state(300, 99.0));
        assert_eq!(buffer.snaps.last().unwrap().1.t_ms, 500);
    }

    #[test]
    fn the_senders_clock_may_wrap() {
        let mut buffer = Buffer::with_delay(100.0);
        buffer.push(1000, state(u32::MAX - 49, 0.0));
        buffer.push(1050, state(0, 0.5));
        buffer.push(1100, state(50, 1.0));
        let s = buffer.sample(1125).unwrap();  
        assert!((s.pos[0] - 0.25).abs() < 1e-3, "{}", s.pos[0]);
    }

    #[test]
    fn a_prediction_runs_on_with_the_acceleration_and_stops_without_backing() {
        let mut b = Buffer::predicting();
        b.push(0, PlayerState { t_ms: 0, pos: [0.0; 3], vel: [10.0, 0.0, 0.0], ..Default::default() });
        b.push(100, PlayerState { t_ms: 100, pos: [1.1, 0.0, 0.0], vel: [11.0, 0.0, 0.0], ..Default::default() });
        let s = b.sample(200).unwrap();
        assert_eq!(s.mode, Mode::Ahead);
        assert!((s.pos[0] - 2.25).abs() < 1e-3, "{:?}", s.pos);
        assert!((s.vel[0] - 12.0).abs() < 1e-3);
        let mut b = Buffer::predicting();
        b.push(0, PlayerState { t_ms: 0, pos: [0.0; 3], vel: [4.0, 0.0, 0.0], ..Default::default() });
        b.push(100, PlayerState { t_ms: 100, pos: [0.3, 0.0, 0.0], vel: [2.0, 0.0, 0.0], ..Default::default() });
        let s = b.sample(350).unwrap();
        let stop = 0.3 + 2.0 * (2.0 / 12.0) - 0.5 * 12.0 * (2.0f32 / 12.0).powi(2);
        assert!((s.pos[0] - stop).abs() < 1e-3, "{:?} {stop}", s.pos);
        assert_eq!(s.vel, [0.0; 3]);
    }

    #[test]
    fn heading_turns_the_short_way() {
        let a = 3.0f32;
        let b = -3.0f32;  
        let mid = lerp_angle(a, b, 0.5);
        assert!((mid - (a + 0.1416)).abs() < 1e-3, "{mid}");
    }

    #[test]
    fn only_the_newest_are_kept() {
        let buffer = fed(0, 10_000);
        assert_eq!(buffer.snaps.len(), KEEP);
    }
}
